use clap_complete::{Shell as CompletionShell, generate};

use lvm::core::config;
use lvm::language::{self, LanguageRegistry};

use crate::commands::shell::Shell;
use crate::commands::{cli, output};

pub(crate) fn env(registry: &LanguageRegistry) {
    let Some(lvm_home_path) = config::lvm_home().ok() else {
        output::warn("Cannot determine LVM home directory");
        return;
    };

    let mut path_entries: Vec<std::path::PathBuf> = Vec::new();
    let mut extra_vars = Vec::new();
    for name in registry.list_names() {
        let Some(lang) = registry.get(name) else {
            continue;
        };
        if !lang.global_current_version().is_ok_and(|v| v.is_some()) {
            continue;
        }
        for dir in std::iter::once(lang.current_bin_dir()).chain(lang.env_extra_paths()) {
            if !path_entries.contains(&dir) {
                path_entries.push(dir);
            }
        }
        extra_vars.extend(lang.env_extra_vars());
    }
    // Keep the legacy bin directory as a final fallback for setups that rely
    // on ~/.lvm/bin symlinks; language `current` dirs take precedence.
    let bin_path = lvm_home_path.join(config::BIN_DIR);
    if !path_entries.contains(&bin_path) {
        path_entries.push(bin_path);
    }

    let sep = language::path_separator();
    let path_str = path_entries
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(sep);

    if cfg!(windows) {
        println!("set \"LVM_HOME={}\"", lvm_home_path.display());
        for (key, val) in extra_vars {
            println!("set \"{key}={}\"", val.display());
        }
        println!("set \"PATH={path_str};%PATH%\"");
    } else {
        let var_names: std::collections::BTreeSet<&'static str> = registry
            .list_names()
            .iter()
            .filter_map(|name| registry.get(name))
            .flat_map(|lang| lang.env_var_names())
            .collect();
        for line in Shell::Bash.base_init(&var_names) {
            println!("{line}");
        }
        println!(
            "export LVM_HOME={}",
            Shell::Bash.quote(&lvm_home_path.to_string_lossy())
        );
        for (key, val) in extra_vars {
            println!("{}", Shell::Bash.set(key, &val.to_string_lossy()));
        }
        let path_prefix = format!("{path_str}{sep}");
        println!("export PATH={}\"$PATH\"", Shell::Bash.quote(&path_prefix));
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
