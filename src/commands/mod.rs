pub(crate) mod alias;
pub(crate) mod cache;
pub(crate) mod cli;
pub(crate) mod current;
pub(crate) mod debug;
pub(crate) mod dispatch;
pub(crate) mod env;
pub(crate) mod hook;
pub(crate) mod install;
pub(crate) mod list;
pub(crate) mod output;
pub(crate) mod prune;
pub(crate) mod reinstall;
pub(crate) mod shell;
pub(crate) mod uninstall;
pub(crate) mod use_version;
pub(crate) mod which;

use lvm::core::config;

pub(crate) use alias::{alias, unalias};
pub(crate) use cache::cache_clear;
pub(crate) use current::{current, current_all};
pub(crate) use debug::debug;

pub(crate) use env::{env, env_completions};
pub(crate) use hook::hook;
pub(crate) use install::install_plans;
pub(crate) use list::{list, list_remote};
pub(crate) use prune::prune;
pub(crate) use reinstall::reinstall_packages;
pub(crate) use uninstall::uninstall;
pub(crate) use use_version::{use_shell, use_version};
pub(crate) use which::which;

use anyhow::{Context, Result};
use lvm::core::version::resolve_partial_version;
use lvm::language::{self, Language, LanguageRegistry};
use semver::Version;

pub(crate) fn flush() {
    language::flush_reports_to_stdout();
}

pub(crate) fn get_language<'a>(
    registry: &'a LanguageRegistry,
    name: &str,
) -> Result<&'a dyn Language> {
    registry.get(name).with_context(|| {
        let available = registry.list_names().join(config::LIST_SEPARATOR);
        format!("Unknown language '{name}', available: {available}")
    })
}

/// Whether LVM can activate a version of this language at all: either a
/// global `current` link exists, or at least one version is installed.
/// Languages that were never installed must not appear in generated
/// environment scripts or have their variables touched.
pub(crate) fn is_manageable(p: &dyn Language) -> bool {
    p.global_current_version().is_ok_and(|v| v.is_some())
        || p.list_installed().is_ok_and(|v| !v.is_empty())
}

/// Resolve a version against locally installed releases when possible,
/// avoiding network calls. Returns None if the version is not installed.
pub(crate) fn try_resolve_installed_local(
    p: &dyn Language,
    version: &str,
) -> Result<Option<String>> {
    let candidate = version.trim().trim_start_matches('v');

    if let Ok(ver) = Version::parse(candidate) {
        let resolved = ver.to_string();
        if p.is_installed(&p.version_dir(&resolved)) {
            return Ok(Some(resolved));
        }
        return Ok(None);
    }

    let installed = p.list_installed()?;
    if installed.is_empty() {
        return Ok(None);
    }

    let avail: Vec<Version> = installed
        .iter()
        .filter_map(|s| Version::parse(s).ok())
        .collect();
    if avail.is_empty() {
        return Ok(None);
    }

    match resolve_partial_version(candidate, &avail, p.name()) {
        Ok(resolved) if p.is_installed(&p.version_dir(&resolved)) => Ok(Some(resolved)),
        Ok(_) | Err(_) => Ok(None),
    }
}

pub(crate) fn binary_dir(
    registry: &LanguageRegistry,
    language: &str,
    version: &str,
) -> Result<std::path::PathBuf> {
    let lang = get_language(registry, language)?;
    let bin_path = lang.binary_path(version)?;
    std::path::Path::new(&bin_path)
        .parent()
        .map(std::path::Path::to_path_buf)
        .context("Cannot determine binary directory")
}
