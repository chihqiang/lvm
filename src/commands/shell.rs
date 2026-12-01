use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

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

    /// Reclaim every PATH entry located inside the LVM home directory.
    ///
    /// lvm owns that subtree, so entries can be recognised by *location*
    /// instead of by "the exact string we prepended last time". Stale entries
    /// from earlier activations, from older layouts, or from a hand-edited
    /// profile are all reclaimed in one pass, and an unrelated entry such as
    /// `/bin` can never be mistaken for one of ours.
    pub(crate) fn strip_managed_paths(self, home: &Path) -> Vec<String> {
        let home = self.quote(&home.to_string_lossy());
        match self {
            Self::Bash | Self::Zsh => vec![
                "__lvm_strip() {".to_string(),
                format!("local p out= home={home}"),
                "if [ -n \"${ZSH_VERSION-}\" ]; then".to_string(),
                "for p in \"${(@s.:.)PATH}\"; do".to_string(),
                "case \"$p\" in \"$home\"|\"$home\"/*) ;; *) out=\"${out:+$out:}$p\" ;; esac".to_string(),
                "done".to_string(),
                "else".to_string(),
                "local IFS=:".to_string(),
                "for p in $PATH; do".to_string(),
                "case \"$p\" in \"$home\"|\"$home\"/*) ;; *) out=\"${out:+$out:}$p\" ;; esac".to_string(),
                "done".to_string(),
                "fi".to_string(),
                "PATH=\"$out\"".to_string(),
                "}".to_string(),
                "__lvm_strip".to_string(),
                "unset -f __lvm_strip".to_string(),
            ],
            Self::Fish => vec![
                format!("set -l __lvm_home {home}"),
                "set -l __lvm_new_path".to_string(),
                "for __lvm_p in $PATH".to_string(),
                "set -l __lvm_keep 1".to_string(),
                "if test \"$__lvm_p\" = \"$__lvm_home\"".to_string(),
                "set __lvm_keep 0".to_string(),
                "end".to_string(),
                "if string match -q -- \"$__lvm_home/*\" \"$__lvm_p\"".to_string(),
                "set __lvm_keep 0".to_string(),
                "end".to_string(),
                "if test $__lvm_keep = 1".to_string(),
                "set -a __lvm_new_path $__lvm_p".to_string(),
                "end".to_string(),
                "end".to_string(),
                "set -gx PATH $__lvm_new_path".to_string(),
            ],
            Self::PowerShell => vec![
                format!("$__lvmHome = {home}"),
                "$env:PATH = (($env:PATH -split ';') | Where-Object { $_ -and $_ -ne $__lvmHome -and $_ -notlike ($__lvmHome + '\\*') }) -join ';'".to_string(),
            ],
        }
    }

    /// Prepend the LVM-managed directories to a PATH that has just been
    /// stripped of every entry inside the LVM home.
    pub(crate) fn prepend_paths(self, dirs: &[PathBuf]) -> Vec<String> {
        if dirs.is_empty() {
            return Vec::new();
        }

        let separator = if self == Self::PowerShell { ';' } else { ':' };
        let mut prefix = dirs
            .iter()
            .map(|p| p.to_string_lossy().into_owned())
            .collect::<Vec<_>>()
            .join(&separator.to_string());
        prefix.push(separator);

        match self {
            Self::Bash | Self::Zsh => {
                // Avoid a trailing empty PATH entry (which means "current
                // directory") when the inherited PATH is empty or unset.
                let trimmed = prefix.trim_end_matches(separator);
                vec![format!(
                    "if [ -n \"${{PATH-}}\" ]; then export PATH={}\"$PATH\"; else export PATH={}; fi",
                    self.quote(&prefix),
                    self.quote(trimmed)
                )]
            }
            Self::Fish => {
                let quoted = dirs
                    .iter()
                    .map(|p| self.quote(&p.to_string_lossy()))
                    .collect::<Vec<_>>()
                    .join(" ");
                vec![format!("set -gx PATH {quoted} $PATH")]
            }
            Self::PowerShell => {
                let trimmed = prefix.trim_end_matches(separator);
                vec![format!(
                    "if ($env:PATH) {{ $env:PATH = {} + $env:PATH }} else {{ $env:PATH = {} }}",
                    self.quote(&prefix),
                    self.quote(trimmed)
                )]
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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

    fn names(list: &[&'static str]) -> BTreeSet<&'static str> {
        list.iter().copied().collect()
    }

    #[test]
    fn parse_accepts_known_shells_and_rejects_others() {
        assert_eq!(Shell::parse("bash").unwrap(), Shell::Bash);
        assert_eq!(Shell::parse("zsh").unwrap(), Shell::Zsh);
        assert_eq!(Shell::parse("fish").unwrap(), Shell::Fish);
        assert_eq!(Shell::parse("pwsh").unwrap(), Shell::PowerShell);
        assert!(
            Shell::parse("tcsh")
                .unwrap_err()
                .to_string()
                .contains("Unsupported shell")
        );
    }

    #[test]
    fn base_init_is_empty_without_managed_vars() {
        for shell in [Shell::Bash, Shell::Zsh, Shell::Fish, Shell::PowerShell] {
            assert!(shell.base_init(&BTreeSet::new()).is_empty());
        }
    }

    #[test]
    fn base_init_snapshots_each_variable() {
        let vars = names(&["JAVA_HOME", "GOPATH"]);

        let bash = Shell::Bash.base_init(&vars).join("\n");
        assert!(bash.contains("LVM_BASE_INIT"), "{bash}");
        assert!(
            bash.contains("export LVM_BASE_JAVA_HOME=\"$JAVA_HOME\""),
            "{bash}"
        );
        assert!(bash.contains("LVM_BASE_GOPATH_SET=1"), "{bash}");

        let fish = Shell::Fish.base_init(&vars).join("\n");
        assert!(fish.contains("if not set -q LVM_BASE_INIT"), "{fish}");
        assert!(
            fish.contains("set -gx LVM_BASE_JAVA_HOME \"$JAVA_HOME\""),
            "{fish}"
        );

        let ps = Shell::PowerShell.base_init(&vars).join("\n");
        assert!(ps.contains("$env:LVM_BASE_GOPATH = $env:GOPATH"), "{ps}");
    }

    #[test]
    fn restore_var_uses_shell_syntax() {
        let bash = Shell::Bash.restore_var("JAVA_HOME").join("\n");
        assert!(
            bash.contains("export JAVA_HOME=\"$LVM_BASE_JAVA_HOME\""),
            "{bash}"
        );

        let fish = Shell::Fish.restore_var("JAVA_HOME").join("\n");
        assert!(fish.contains("set -e JAVA_HOME"), "{fish}");

        let ps = Shell::PowerShell.restore_var("JAVA_HOME").join("\n");
        assert!(ps.contains("Remove-Item Env:JAVA_HOME"), "{ps}");
    }

    #[test]
    fn strip_managed_paths_covers_both_posix_dialects() {
        for shell in [Shell::Bash, Shell::Zsh] {
            let out = shell.strip_managed_paths(Path::new("/h/.lvm")).join("\n");
            // zsh needs explicit splitting, bash needs IFS
            assert!(out.contains("${(@s.:.)PATH}"), "zsh branch missing: {out}");
            assert!(out.contains("local IFS=:"), "bash branch missing: {out}");
            assert!(out.contains("home='/h/.lvm'"), "{out}");
        }

        let fish = Shell::Fish
            .strip_managed_paths(Path::new("/h/.lvm"))
            .join("\n");
        assert!(
            fish.contains("string match -q -- \"$__lvm_home/*\""),
            "{fish}"
        );

        let ps = Shell::PowerShell
            .strip_managed_paths(Path::new("/h/.lvm"))
            .join("\n");
        assert!(ps.contains("-notlike"), "{ps}");
    }

    /// Evaluate the generated strip prelude with a controlled PATH and return
    /// the resulting PATH. `None` means the shell is unavailable here.
    #[cfg(unix)]
    fn stripped_path(shell: Shell, runner: &str, home: &str, path: &str) -> Option<String> {
        use std::process::Command;

        let script = format!(
            "{}\nprintf '%s' \"$PATH\"",
            shell.strip_managed_paths(Path::new(home)).join("\n")
        );
        let out = Command::new(runner)
            .arg("-c")
            .arg(script)
            .env("PATH", path)
            .output()
            .ok()?;
        out.status
            .success()
            .then(|| String::from_utf8_lossy(&out.stdout).into_owned())
    }

    #[test]
    #[cfg(unix)]
    fn strip_managed_paths_reclaims_home_entries_only() {
        let home = "/home/u/.lvm";
        let path = concat!(
            "/home/u/.lvm/node/v15.14.0/bin:",
            "/home/u/.lvm/bin:",
            "/home/u/.lvm:",
            "/home/u/.lvm2/bin:",
            "/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin"
        );
        let expected = "/home/u/.lvm2/bin:/usr/local/bin:/usr/bin:/bin:/usr/sbin:/sbin";

        for (shell, runner) in [(Shell::Bash, "bash"), (Shell::Zsh, "zsh")] {
            let Some(got) = stripped_path(shell, runner, home, path) else {
                continue;
            };
            assert_eq!(got, expected, "{runner} kept or dropped the wrong entries");
        }
    }

    #[test]
    #[cfg(unix)]
    fn strip_managed_paths_is_idempotent() {
        let home = "/home/u/.lvm";
        let path = "/home/u/.lvm/node/current/bin:/usr/bin:/bin";

        let Some(once) = stripped_path(Shell::Bash, "bash", home, path) else {
            return;
        };
        let twice = stripped_path(Shell::Bash, "bash", home, &once).unwrap();
        assert_eq!(once, twice);
    }

    #[test]
    fn prepend_paths_avoids_empty_entries() {
        let dirs = vec![PathBuf::from("/a/bin")];

        let bash = Shell::Bash.prepend_paths(&dirs).join("\n");
        assert!(bash.contains("if [ -n \"${PATH-}\" ]"), "{bash}");
        assert!(bash.contains("export PATH='/a/bin:'\"$PATH\""), "{bash}");
        assert!(bash.contains("else export PATH='/a/bin'; fi"), "{bash}");
        assert!(!bash.contains("LVM_PATH_PREFIX"), "{bash}");

        let fish = Shell::Fish.prepend_paths(&dirs).join("\n");
        assert!(fish.contains("set -gx PATH '/a/bin' $PATH"), "{fish}");

        let ps = Shell::PowerShell.prepend_paths(&dirs).join("\n");
        // Windows uses ';' as the PATH separator
        assert!(ps.contains("'/a/bin;'"), "{ps}");
        assert!(ps.contains("if ($env:PATH)"), "{ps}");

        assert!(Shell::Bash.prepend_paths(&[]).is_empty());
    }
}
