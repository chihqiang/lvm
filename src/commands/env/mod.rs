use clap_complete::{Shell as CompletionShell, generate};

use lvm::core::config;
use lvm::language::LanguageRegistry;

use crate::commands::shell::Shell;
use crate::commands::{cli, is_manageable, output};

fn path_entries(registry: &LanguageRegistry) -> Vec<std::path::PathBuf> {
    let mut entries = Vec::new();
    for name in registry.list_names() {
        let Some(lang) = registry.get(name) else {
            continue;
        };
        if !lang.global_current_version().is_ok_and(|v| v.is_some()) {
            continue;
        }
        for dir in std::iter::once(lang.current_bin_dir()).chain(lang.env_extra_paths()) {
            if !entries.contains(&dir) {
                entries.push(dir);
            }
        }
    }
    // Keep the legacy bin directory as a final fallback for setups that rely
    // on ~/.lvm/bin symlinks; language `current` dirs take precedence.
    let bin_path = config::lvm_home_cached().join(config::BIN_DIR);
    if !entries.contains(&bin_path) {
        entries.push(bin_path);
    }
    entries
}

fn env_var_names(registry: &LanguageRegistry) -> std::collections::BTreeSet<&'static str> {
    // Only languages that can actually be activated need their variables
    // snapshotted; never-installed languages are left untouched.
    registry
        .list_names()
        .iter()
        .filter_map(|name| registry.get(name))
        .filter(|lang| is_manageable(*lang))
        .flat_map(|lang| lang.env_var_names())
        .collect()
}

pub(crate) fn env(registry: &LanguageRegistry) {
    let Some(lvm_home_path) = config::lvm_home().ok() else {
        output::warn("Cannot determine LVM home directory");
        return;
    };

    let entries = path_entries(registry);
    let extra_vars: Vec<_> = registry
        .list_names()
        .iter()
        .filter_map(|name| registry.get(name))
        .filter(|lang| lang.global_current_version().is_ok_and(|v| v.is_some()))
        .flat_map(|lang| lang.env_extra_vars())
        .collect();

    if cfg!(windows) {
        let path_str = entries
            .iter()
            .map(|p| p.display().to_string())
            .collect::<Vec<_>>()
            .join(";");
        println!("set \"LVM_HOME={}\"", lvm_home_path.display());
        println!("set \"LVM_INIT=1\"");
        for (key, val) in extra_vars {
            println!("set \"{key}={}\"", val.display());
        }
        println!("set \"PATH={path_str};%PATH%\"");
        return;
    }

    let shell = Shell::Bash;
    let mut lines = shell.base_init(&env_var_names(registry));
    lines.push(format!(
        "export LVM_HOME={}",
        shell.quote(&lvm_home_path.to_string_lossy())
    ));
    lines.push(shell.set("LVM_INIT", "1"));
    for (key, val) in extra_vars {
        lines.push(shell.set(key, &val.to_string_lossy()));
    }
    // Reclaim everything lvm put on PATH before re-emitting it, so
    // re-sourcing the shell config cannot grow PATH with stale or duplicate
    // entries, whatever version they came from.
    lines.extend(shell.strip_managed_paths(&lvm_home_path));
    lines.extend(shell.prepend_paths(&entries));
    for line in lines {
        println!("{line}");
    }
}

pub(crate) fn env_completions(shell: &str) {
    let mut cmd = cli::build_cli();
    match shell {
        "bash" => generate(
            CompletionShell::Bash,
            &mut cmd,
            "lvm",
            &mut std::io::stdout(),
        ),
        "zsh" => generate(
            CompletionShell::Zsh,
            &mut cmd,
            "lvm",
            &mut std::io::stdout(),
        ),
        "fish" => generate(
            CompletionShell::Fish,
            &mut cmd,
            "lvm",
            &mut std::io::stdout(),
        ),
        _ => output::warn(format!(
            "Unknown shell '{shell}', supported: bash, zsh, fish"
        )),
    }
}
