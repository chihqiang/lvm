use std::collections::{BTreeSet, HashMap};
use std::path::PathBuf;

use anyhow::Result;
use lvm::core::alias;
use lvm::core::config;
use lvm::language::{Language, LanguageRegistry};

use crate::commands::shell::Shell;
use crate::commands::{is_manageable, output, try_resolve_installed_local};

enum Planned {
    Version(String),
    System,
    Fallback,
}

fn push_unique(dirs: &mut Vec<PathBuf>, dir: PathBuf) {
    if !dirs.contains(&dir) {
        dirs.push(dir);
    }
}

/// Resolve an alias (e.g. `default` or a user-defined name) to its version.
/// Values that are not valid alias names (`lts/iron`, bare versions) are
/// returned unchanged.
fn resolve_alias(p: &dyn Language, value: &str) -> String {
    match alias::get_alias(p.name(), value) {
        Ok(Some(target)) => target,
        Ok(None) | Err(_) => value.to_string(),
    }
}

pub(crate) fn use_shell(
    registry: &LanguageRegistry,
    plans: &[(String, Option<String>)],
    shell_name: &str,
) -> Result<()> {
    let shell = Shell::parse(shell_name)?;

    let names: Vec<&str> = registry.list_names();
    // Languages that were never installed have nothing to activate: skip them
    // entirely so their variables and PATH entries are left untouched.
    let manageable: BTreeSet<&str> = names
        .iter()
        .copied()
        .filter(|name| registry.get(name).is_some_and(is_manageable))
        .collect();
    let var_names: BTreeSet<&'static str> = names
        .iter()
        .filter(|name| manageable.contains(*name))
        .filter_map(|name| registry.get(name))
        .flat_map(|lang| lang.env_var_names())
        .collect();

    let mut lines = shell.base_init(&var_names);

    // An empty plan means "leave the project" (reset), where stale version
    // markers must be cleared for every language.
    let is_reset = plans.is_empty();

    let mut planned: HashMap<String, Planned> = HashMap::new();
    for (lang, version) in plans {
        let Some(language) = registry.get(lang) else {
            continue;
        };
        let state = match version.as_deref() {
            Some(v) => {
                let candidate = resolve_alias(language, v.trim());
                let candidate = candidate.trim();
                if candidate == config::SYSTEM_VERSION_KEYWORD {
                    Planned::System
                } else {
                    match try_resolve_installed_local(language, candidate)? {
                        Some(resolved) => Planned::Version(resolved),
                        None => {
                            output::warn(format!(
                                "{lang} {v} is not installed; using the global version"
                            ));
                            Planned::Fallback
                        }
                    }
                }
            }
            None => {
                output::warn(format!(
                    "No version specified for {lang}; using the global version"
                ));
                Planned::Fallback
            }
        };
        planned.insert(lang.clone(), state);
    }

    let mut assigned_vars: BTreeSet<&'static str> = BTreeSet::new();
    for &name in &names {
        let Some(language) = registry.get(name) else {
            continue;
        };
        let effective = match planned.get(name) {
            Some(Planned::Version(_)) => true,
            Some(Planned::System) => false,
            Some(Planned::Fallback) | None => language.global_current_version()?.is_some(),
        };
        if effective {
            assigned_vars.extend(language.env_var_names());
        }
    }

    // Emit global/fallback values first, then project overrides. This keeps
    // project-level values authoritative for variables shared by languages
    // (for example PUB_CACHE used by both Dart and Flutter).
    for &name in &names {
        let Some(language) = registry.get(name) else {
            continue;
        };
        if !matches!(planned.get(name), Some(Planned::Fallback) | None) {
            continue;
        }
        if !manageable.contains(name) && !planned.contains_key(name) && !is_reset {
            continue;
        }
        lines.push(shell.unset(&language.version_env_var()));
        if language.global_current_version()?.is_some() {
            for (var, value) in language.env_extra_vars() {
                lines.push(shell.set(var, &value.to_string_lossy()));
            }
        } else if manageable.contains(name) {
            for var in language.env_var_names() {
                if !assigned_vars.contains(var) {
                    lines.extend(shell.restore_var(var));
                }
            }
        }
    }

    for &name in &names {
        let Some(language) = registry.get(name) else {
            continue;
        };
        match planned.get(name) {
            Some(Planned::Version(version)) => {
                lines.push(shell.set(&language.version_env_var(), version));
                for (var, value) in language.env_extra_vars_for(version) {
                    lines.push(shell.set(var, &value.to_string_lossy()));
                }
            }
            Some(Planned::System) => {
                lines.push(shell.set(&language.version_env_var(), config::SYSTEM_VERSION_KEYWORD));
                if manageable.contains(name) {
                    for var in language.env_var_names() {
                        if !assigned_vars.contains(var) {
                            lines.extend(shell.restore_var(var));
                        }
                    }
                }
            }
            Some(Planned::Fallback) | None => {}
        }
    }

    // Human-readable summary consumed by the shell hook so entering a project
    // can report which versions were activated. Only re-announced by the hook
    // when the summary changes.
    let mut applied: Vec<String> = Vec::new();
    for &name in &names {
        match planned.get(name) {
            Some(Planned::Version(version)) => applied.push(format!("{name} {version}")),
            Some(Planned::System) => applied.push(format!("{name} system")),
            Some(Planned::Fallback) | None => {}
        }
    }
    if applied.is_empty() {
        lines.push(shell.unset("LVM_ACTIVE_MESSAGE"));
    } else {
        lines.push(shell.set("LVM_ACTIVE_MESSAGE", &applied.join(", ")));
    }

    let mut path_dirs = Vec::new();
    for &name in &names {
        let Some(language) = registry.get(name) else {
            continue;
        };
        match planned.get(name) {
            Some(Planned::Version(version)) => {
                push_unique(
                    &mut path_dirs,
                    language.version_bin_dir(&language.version_dir(version)),
                );
                for dir in language.env_extra_paths_for(version) {
                    push_unique(&mut path_dirs, dir);
                }
            }
            Some(Planned::System) => {}
            Some(Planned::Fallback) | None => {
                if language.global_current_version()?.is_some() {
                    push_unique(&mut path_dirs, language.current_bin_dir());
                    for dir in language.env_extra_paths() {
                        push_unique(&mut path_dirs, dir);
                    }
                }
            }
        }
    }

    // Always keep the legacy bin directory at the tail so behaviour without
    // `lvm env` matches the previous setup once a project is left. It is
    // omitted when a language is pinned to `system`, because the shared
    // directory links every language to the global `current` version.
    let any_system = names
        .iter()
        .any(|name| matches!(planned.get(*name), Some(Planned::System)));
    if !any_system {
        push_unique(
            &mut path_dirs,
            config::lvm_home_cached().join(config::BIN_DIR),
        );
    }

    lines.extend(shell.strip_old_path_prefix());

    let mut system_paths = Vec::new();
    for &name in &names {
        if !matches!(planned.get(name), Some(Planned::System)) {
            continue;
        }
        let Some(language) = registry.get(name) else {
            continue;
        };
        push_unique(&mut system_paths, language.current_bin_dir());
        for dir in language.env_extra_paths() {
            push_unique(&mut system_paths, dir);
        }
        // The legacy shared bin directory links every language into `current`,
        // so it has to be removed to let `system` resolve outside of LVM.
        push_unique(
            &mut system_paths,
            config::lvm_home_cached().join(config::BIN_DIR),
        );
        if let Some(global) = language.global_current_version()? {
            push_unique(
                &mut system_paths,
                language.version_bin_dir(&language.version_dir(&global)),
            );
            for dir in language.env_extra_paths_for(&global) {
                push_unique(&mut system_paths, dir);
            }
        }
    }
    lines.extend(shell.strip_paths(&system_paths));
    // Drop any pre-existing duplicate copies of the entries we are about to
    // prepend (for example a PATH inherited from a shell that used the old
    // `~/.lvm/bin` setup).
    lines.extend(shell.strip_paths(&path_dirs));
    lines.extend(shell.set_path_prefix(&path_dirs));

    println!("{}", lines.join("\n"));
    Ok(())
}
