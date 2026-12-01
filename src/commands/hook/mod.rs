use lvm::core::config;

use crate::commands::output;
use crate::commands::shell::Shell;

const NVM_FILENAME: &str = ".nvmrc";

fn lvm_auto_function() -> String {
    std::env::current_exe()
        .unwrap_or_else(|_| std::path::PathBuf::from("lvm"))
        .to_string_lossy()
        .to_string()
}

const POSIX_AUTO: &str = r#"__lvm_auto() {
    local dir="$PWD" parent out prev
    local __lvm_shell=__SHELL_DEFAULT__
    if [ -n "${ZSH_VERSION-}" ]; then __lvm_shell=zsh; fi
    if [ -n "${BASH_VERSION-}" ]; then __lvm_shell=bash; fi
    while [ -n "$dir" ]; do
        if [ -f "$dir/__LVMRC__" ] || [ -f "$dir/__NVM__" ]; then
            prev="${LVM_ACTIVE_MESSAGE-}"
            if out="$(__BIN__ use --no-default --skip-install --shell "$__lvm_shell" 2>/dev/null)" && [ -n "$out" ]; then
                eval "$out"
                if [ -n "${LVM_ACTIVE_MESSAGE-}" ] && [ "${LVM_ACTIVE_MESSAGE-}" != "$prev" ]; then
                    printf 'lvm: %s\n' "$LVM_ACTIVE_MESSAGE" >&2
                fi
                export LVM_ACTIVE_DIR="$dir"
            fi
            return
        fi
        parent="$(dirname "$dir")"
        if [ "$parent" = "$dir" ]; then break; fi
        dir="$parent"
    done
    if [ -n "${LVM_ACTIVE_DIR-}" ]; then
        if out="$(__BIN__ use --reset --shell "$__lvm_shell" 2>/dev/null)"; then
            eval "$out"
            unset LVM_ACTIVE_DIR
        fi
    elif [ -z "${LVM_PATH_PREFIX-}" ]; then
        # First run without `lvm env`: initialise the global PATH/vars.
        if out="$(__BIN__ use --reset --shell "$__lvm_shell" 2>/dev/null)"; then
            eval "$out"
        fi
    fi
}
"#;

const FISH_AUTO: &str = r#"function __lvm_auto --on-variable PWD --description "Auto-switch .lvmrc versions"
    set -l dir "$PWD"
    while test -n "$dir"
        if test -f "$dir/__LVMRC__"; or test -f "$dir/__NVM__"
            set -l prev "$LVM_ACTIVE_MESSAGE"
            set -l out (__BIN__ use --no-default --skip-install --shell fish 2>/dev/null | string collect)
            if test (count $out) -gt 0; and test -n "$out"
                eval $out
                if set -q LVM_ACTIVE_MESSAGE; and test -n "$LVM_ACTIVE_MESSAGE"
                    if test "$LVM_ACTIVE_MESSAGE" != "$prev"
                        echo "lvm: $LVM_ACTIVE_MESSAGE" >&2
                    end
                end
                set -gx LVM_ACTIVE_DIR "$dir"
            end
            return
        end
        set -l parent (dirname -- "$dir" | string collect)
        if test "$parent" = "$dir"
            break
        end
        set dir "$parent"
    end
    if set -q LVM_ACTIVE_DIR
        set -l out (__BIN__ use --reset --shell fish 2>/dev/null | string collect)
        if test (count $out) -gt 0; and test -n "$out"
            eval $out
            set -e LVM_ACTIVE_DIR
        end
    else if not set -q LVM_PATH_PREFIX
        # First run without `lvm env`: initialise the global PATH/vars.
        set -l out (__BIN__ use --reset --shell fish 2>/dev/null | string collect)
        if test (count $out) -gt 0; and test -n "$out"
            eval $out
        end
    end
end
__lvm_auto
"#;

const POWERSHELL_AUTO: &str = r#"$__lvm_original_prompt = $function:prompt
function global:prompt {
    $dir = Get-Location
    $found = $null
    while ($null -ne $dir) {
        if ((Test-Path (Join-Path $dir '__LVMRC__')) -or (Test-Path (Join-Path $dir '__NVM__'))) {
            $found = $dir
            $prev = $env:LVM_ACTIVE_MESSAGE
            $out = & __BIN__ use --no-default --skip-install --shell powershell 2>$null
            if ($LASTEXITCODE -eq 0) {
                if ($out) { Invoke-Expression ($out -join "`n") }
                if ($env:LVM_ACTIVE_MESSAGE -and $env:LVM_ACTIVE_MESSAGE -ne $prev) {
                    [Console]::Error.WriteLine("lvm: $($env:LVM_ACTIVE_MESSAGE)")
                }
                $env:LVM_ACTIVE_DIR = $dir.Path
            }
            break
        }
        $dir = $dir.Parent
    }
    if (-not $found -and $env:LVM_ACTIVE_DIR) {
        $out = & __BIN__ use --reset --shell powershell 2>$null
        if ($LASTEXITCODE -eq 0) {
            if ($out) { Invoke-Expression ($out -join "`n") }
            Remove-Item Env:LVM_ACTIVE_DIR -ErrorAction SilentlyContinue
        }
    }
    elseif (-not $found -and -not $env:LVM_PATH_PREFIX) {
        # First run without `lvm env`: initialise the global PATH/vars.
        $out = & __BIN__ use --reset --shell powershell 2>$null
        if ($LASTEXITCODE -eq 0) {
            if ($out) { Invoke-Expression ($out -join "`n") }
        }
    }
    & $__lvm_original_prompt
}
"#;

fn render(template: &str, shell: Shell, default_shell: &str) -> String {
    template
        .replace("__BIN__", &shell.quote(&lvm_auto_function()))
        .replace("__SHELL_DEFAULT__", default_shell)
        .replace("__LVMRC__", config::LVM_FILENAME)
        .replace("__NVM__", NVM_FILENAME)
}

fn print_posix_auto(default_shell: &str) {
    print!("{}", render(POSIX_AUTO, Shell::Bash, default_shell));
}

fn hook_bash() {
    print_posix_auto("bash");
    println!(
        "__lvm_auto; [[ \"${{PROMPT_COMMAND-}}\" != *__lvm_auto* ]] && PROMPT_COMMAND=\"__lvm_auto;${{PROMPT_COMMAND-}}\" || true"
    );
}

fn hook_zsh() {
    print_posix_auto("zsh");
    println!("autoload -Uz add-zsh-hook && add-zsh-hook chpwd __lvm_auto && __lvm_auto");
}

fn hook_fish() {
    print!("{}", render(FISH_AUTO, Shell::Fish, "fish"));
}

fn hook_powershell() {
    print!(
        "{}",
        render(POWERSHELL_AUTO, Shell::PowerShell, "powershell")
    );
}

pub(crate) fn hook(shell: Option<&str>) {
    if cfg!(windows) {
        if let Some("powershell") = shell {
            hook_powershell();
        } else {
            output::warn("Shell auto-hook is not supported on Windows");
            let home_path =
                config::lvm_home().unwrap_or_else(|_| std::path::PathBuf::from("./.lvm"));
            output::info(format!(
                "Manually add {} to your PATH and use 'lvm use' in your project directories",
                home_path.join(config::BIN_DIR).display()
            ));
        }
        return;
    }

    match shell {
        Some("bash") => hook_bash(),
        Some("zsh") => hook_zsh(),
        Some("fish") => hook_fish(),
        Some("powershell" | "pwsh") => hook_powershell(),
        None => {
            print_posix_auto("bash");
            println!(
                "[[ -n \"${{BASH_VERSION-}}\" ]] && {{ __lvm_auto; [[ \"${{PROMPT_COMMAND-}}\" != *__lvm_auto* ]] && PROMPT_COMMAND=\"__lvm_auto;${{PROMPT_COMMAND-}}\" || true; }}"
            );
            println!(
                "[[ -n \"${{ZSH_VERSION-}}\" ]] && {{ autoload -Uz add-zsh-hook && add-zsh-hook chpwd __lvm_auto && __lvm_auto; }}"
            );
        }
        Some(s) => output::warn(format!(
            "Unknown shell '{s}', supported: bash, zsh, fish, powershell"
        )),
    }
}
