use std::collections::BTreeSet;
use std::path::PathBuf;

use anyhow::{Result, bail};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::enum_variant_names)]
pub(crate) enum Shell {
    Bash,
    Zsh,
    Fish,
    PowerShell,
}

impl Shell {
    pub(crate) fn parse(value: &str) -> Result<Self> {
        match value {
            "bash" => Ok(Self::Bash),
            "zsh" => Ok(Self::Zsh),
            "fish" => Ok(Self::Fish),
            "powershell" | "pwsh" => Ok(Self::PowerShell),
            other => bail!("Unsupported shell '{other}', supported: bash, zsh, fish, powershell"),
        }
    }

    pub(crate) fn quote(self, value: &str) -> String {
        match self {
            Self::Bash | Self::Zsh => format!("'{}'", value.replace('\'', "'\\''")),
            Self::Fish => format!("'{}'", value.replace('\\', "\\\\").replace('\'', "\\'")),
            Self::PowerShell => format!("'{}'", value.replace('\'', "''")),
        }
    }

    pub(crate) fn set(self, name: &str, value: &str) -> String {
        match self {
            Self::Bash | Self::Zsh => format!("export {name}={}", self.quote(value)),
            Self::Fish => format!("set -gx {name} {}", self.quote(value)),
            Self::PowerShell => format!("$env:{name} = {}", self.quote(value)),
        }
    }

    pub(crate) fn unset(self, name: &str) -> String {
        match self {
            Self::Bash | Self::Zsh => format!("unset {name}"),
            Self::Fish => format!("set -e {name}"),
            Self::PowerShell => format!("Remove-Item Env:{name} -ErrorAction SilentlyContinue"),
        }
    }

    /// Capture the user's original values once so project overrides can be undone.
    pub(crate) fn base_init(self, names: &BTreeSet<&str>) -> Vec<String> {
        if names.is_empty() {
            return Vec::new();
        }

        let mut lines = Vec::new();
        match self {
            Self::Bash | Self::Zsh => {
                lines.push("if [ -z \"${LVM_BASE_INIT-}\" ]; then".to_string());
                for name in names {
                    lines.push(format!(
                        "if [ \"${{{name}+1}}\" ]; then export LVM_BASE_{name}=\"${name}\"; export LVM_BASE_{name}_SET=1; else unset LVM_BASE_{name}; unset LVM_BASE_{name}_SET; fi"
                    ));
                }
                lines.push("export LVM_BASE_INIT=1".to_string());
                lines.push("fi".to_string());
            }
            Self::Fish => {
                lines.push("if not set -q LVM_BASE_INIT".to_string());
                for name in names {
                    lines.push(format!("if set -q {name}"));
                    lines.push(format!("set -gx LVM_BASE_{name} \"${name}\""));
                    lines.push(format!("set -gx LVM_BASE_{name}_SET 1"));
                    lines.push("else".to_string());
                    lines.push(format!("set -e LVM_BASE_{name}"));
                    lines.push(format!("set -e LVM_BASE_{name}_SET"));
                    lines.push("end".to_string());
                }
                lines.push("set -gx LVM_BASE_INIT 1".to_string());
                lines.push("end".to_string());
            }
            Self::PowerShell => {
                lines.push("if (-not $env:LVM_BASE_INIT) {".to_string());
                for name in names {
                    lines.push(format!(
                        "if (Test-Path Env:{name}) {{ $env:LVM_BASE_{name} = $env:{name}; $env:LVM_BASE_{name}_SET = '1' }} else {{ Remove-Item Env:LVM_BASE_{name} -ErrorAction SilentlyContinue; Remove-Item Env:LVM_BASE_{name}_SET -ErrorAction SilentlyContinue }}"
                    ));
                }
                lines.push("$env:LVM_BASE_INIT = '1'".to_string());
                lines.push("}".to_string());
            }
        }
        lines
    }

    pub(crate) fn restore_var(self, name: &str) -> Vec<String> {
        match self {
            Self::Bash | Self::Zsh => vec![format!(
                "if [ -n \"${{LVM_BASE_{name}_SET-}}\" ]; then export {name}=\"$LVM_BASE_{name}\"; else unset {name}; fi"
            )],
            Self::Fish => vec![
                format!("if set -q LVM_BASE_{name}_SET"),
                format!("set -gx {name} \"$LVM_BASE_{name}\""),
                "else".to_string(),
                format!("set -e {name}"),
                "end".to_string(),
            ],
            Self::PowerShell => vec![format!(
                "if ($env:LVM_BASE_{name}_SET) {{ $env:{name} = $env:LVM_BASE_{name} }} else {{ Remove-Item Env:{name} -ErrorAction SilentlyContinue }}"
            )],
        }
    }

    pub(crate) fn strip_old_path_prefix(self) -> Vec<String> {
        match self {
            Self::Bash | Self::Zsh => vec![
                r#"if [ -n "${LVM_PATH_PREFIX-}" ]; then case "$PATH" in "$LVM_PATH_PREFIX"*) PATH="${PATH#"$LVM_PATH_PREFIX"}" ;; esac; fi"#.to_string(),
            ],
            Self::Fish => vec![
                "if set -q LVM_PATH_PREFIX; and test -n \"$LVM_PATH_PREFIX\"".to_string(),
                "set -l __lvm_old_path (string split ':' -- \"$LVM_PATH_PREFIX\")".to_string(),
                "set -l __lvm_new_path".to_string(),
                "for __lvm_p in $PATH".to_string(),
                "if not contains -- $__lvm_p $__lvm_old_path".to_string(),
                "set -a __lvm_new_path $__lvm_p".to_string(),
                "end".to_string(),
                "end".to_string(),
                "set -gx PATH $__lvm_new_path".to_string(),
                "end".to_string(),
            ],
            Self::PowerShell => vec![
                "if ($env:LVM_PATH_PREFIX -and $env:PATH.StartsWith($env:LVM_PATH_PREFIX)) {".to_string(),
                "$env:PATH = $env:PATH.Substring($env:LVM_PATH_PREFIX.Length)".to_string(),
                "}".to_string(),
            ],
        }
    }

    pub(crate) fn strip_paths(self, paths: &[PathBuf]) -> Vec<String> {
        if paths.is_empty() {
            return Vec::new();
        }

        match self {
            Self::Bash => {
                let patterns = paths
                    .iter()
                    .map(|p| self.quote(&p.to_string_lossy()))
                    .collect::<Vec<_>>()
                    .join("|");
                vec![
                    "__lvm_strip_path() {".to_string(),
                    "local p out= IFS=:".to_string(),
                    "for p in $PATH; do".to_string(),
                    format!("case \"$p\" in {patterns}) ;;"),
                    "*) out=\"${out:+$out:}$p\" ;;".to_string(),
                    "esac".to_string(),
                    "done".to_string(),
                    "PATH=\"$out\"".to_string(),
                    "}".to_string(),
                    "__lvm_strip_path".to_string(),
                    "unset -f __lvm_strip_path".to_string(),
                ]
            }
            Self::Zsh => {
                let patterns = paths
                    .iter()
                    .map(|p| self.quote(&p.to_string_lossy()))
                    .collect::<Vec<_>>()
                    .join("|");
                vec![
                    "__lvm_strip_path() {".to_string(),
                    "local p out=".to_string(),
                    "for p in ${(s.:.)PATH}; do".to_string(),
                    format!("case \"$p\" in {patterns}) ;;"),
                    "*) out=\"${out:+$out:}$p\" ;;".to_string(),
                    "esac".to_string(),
                    "done".to_string(),
                    "PATH=\"$out\"".to_string(),
                    "}".to_string(),
                    "__lvm_strip_path".to_string(),
                    "unset -f __lvm_strip_path".to_string(),
                ]
            }
            Self::Fish => {
                let quoted = paths
                    .iter()
                    .map(|p| self.quote(&p.to_string_lossy()))
                    .collect::<Vec<_>>()
                    .join(" ");
                vec![
                    "set -l __lvm_new_path".to_string(),
                    "for __lvm_p in $PATH".to_string(),
                    format!("if not contains -- $__lvm_p {quoted}"),
                    "set -a __lvm_new_path $__lvm_p".to_string(),
                    "end".to_string(),
                    "end".to_string(),
                    "set -gx PATH $__lvm_new_path".to_string(),
                ]
            }
            Self::PowerShell => {
                let quoted = paths
                    .iter()
                    .map(|p| self.quote(&p.to_string_lossy()))
                    .collect::<Vec<_>>()
                    .join(",");
                vec![format!(
                    "$env:PATH = (($env:PATH -split ';') | Where-Object {{ $_ -notin @({quoted}) }}) -join ';'"
                )]
            }
        }
    }

    pub(crate) fn set_path_prefix(self, dirs: &[PathBuf]) -> Vec<String> {
        let separator = if self == Self::PowerShell { ';' } else { ':' };
        let prefix = if dirs.is_empty() {
            String::new()
        } else {
            let mut prefix = dirs
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect::<Vec<_>>()
                .join(&separator.to_string());
            prefix.push(separator);
            prefix
        };

        match self {
            Self::Bash | Self::Zsh => {
                let mut lines = vec![format!("export LVM_PATH_PREFIX={}", self.quote(&prefix))];
                if !prefix.is_empty() {
                    lines.push(format!("export PATH={}\"$PATH\"", self.quote(&prefix)));
                }
                lines
            }
            Self::Fish => {
                let mut lines = vec![format!("set -gx LVM_PATH_PREFIX {}", self.quote(&prefix))];
                if !dirs.is_empty() {
                    let quoted = dirs
                        .iter()
                        .map(|p| self.quote(&p.to_string_lossy()))
                        .collect::<Vec<_>>()
                        .join(" ");
                    lines.push(format!("set -gx PATH {quoted} $PATH"));
                }
                lines
            }
            Self::PowerShell => {
                let mut lines = vec![format!("$env:LVM_PATH_PREFIX = {}", self.quote(&prefix))];
                if !prefix.is_empty() {
                    lines.push(format!("$env:PATH = {} + $env:PATH", self.quote(&prefix)));
                }
                lines
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Shell;

    #[test]
    fn posix_quotes_single_quotes() {
        assert_eq!(Shell::Bash.quote("a'b"), "'a'\\''b'");
        assert_eq!(Shell::Bash.set("X", "a'b"), "export X='a'\\''b'");
    }

    #[test]
    fn fish_quotes_single_quotes_and_backslashes() {
        assert_eq!(Shell::Fish.quote("a'b\\c"), "'a\\'b\\\\c'");
        assert_eq!(Shell::Fish.set("X", "a'b"), "set -gx X 'a\\'b'");
    }

    #[test]
    fn powershell_doubles_single_quotes() {
        assert_eq!(Shell::PowerShell.quote("a'b"), "'a''b'");
        assert_eq!(Shell::PowerShell.set("X", "a'b"), "$env:X = 'a''b'");
    }

    #[test]
    fn unset_uses_shell_syntax() {
        assert_eq!(Shell::Bash.unset("X"), "unset X");
        assert_eq!(Shell::Fish.unset("X"), "set -e X");
        assert!(Shell::PowerShell.unset("X").contains("Remove-Item Env:X"));
    }
}
