use std::fs;
use std::path::{Path, PathBuf};

use crate::core::alias;
use crate::core::config;
use crate::core::fslink;
use crate::core::report::report;
use crate::core::version::compare_versions;
use anyhow::{Context, Result, bail};

pub trait Language: Send + Sync {
    fn name(&self) -> &str;

    fn install(&self, version: Option<&str>) -> Result<String>;

    fn latest_version(&self) -> Result<String>;

    // ─── Language constants (can override) ───

    fn version_prefix(&self) -> &'static str {
        "v"
    }

    fn strip_version_prefix<'a>(&self, version: &'a str) -> &'a str {
        version.trim_start_matches(self.version_prefix())
    }

    fn subdir_name(&self) -> &str {
        self.name()
    }

    fn binary_name(&self) -> &str {
        self.name()
    }

    /// Directory, relative to an installed version, that holds executables.
    /// Empty when the executables live at the root of the version directory
    /// (e.g. Node.js on Windows).
    fn bin_subdir(&self) -> &'static str {
        config::BIN_DIR
    }

    fn bin_file_name(&self) -> String {
        format!("{}{}", self.binary_name(), std::env::consts::EXE_SUFFIX)
    }

    // ─── Path helpers ───

    fn lvm_dir(&self) -> PathBuf {
        config::lvm_home_cached().join(self.subdir_name())
    }

    fn current_link(&self) -> PathBuf {
        config::lvm_home_cached()
            .join(config::CURRENT_DIR)
            .join(self.subdir_name())
    }

    fn bin_link(&self) -> PathBuf {
        config::lvm_home_cached()
            .join(config::BIN_DIR)
            .join(format!(
                "{}{}",
                self.binary_name(),
                std::env::consts::EXE_SUFFIX
            ))
    }

    fn version_dir(&self, version: &str) -> PathBuf {
        let prefix = self.version_prefix();
        self.lvm_dir()
            .join(format!("{prefix}{}", self.strip_version_prefix(version)))
    }

    /// Directory containing the executables of an installed version.
    fn version_bin_dir(&self, version_dir: &Path) -> PathBuf {
        match self.bin_subdir() {
            "" => version_dir.to_path_buf(),
            sub => version_dir.join(sub),
        }
    }

    /// Executable directory reachable through the `current` symlink.
    fn current_bin_dir(&self) -> PathBuf {
        self.version_bin_dir(&self.current_link())
    }

    fn is_installed(&self, version_dir: &Path) -> bool {
        self.version_bin_dir(version_dir)
            .join(self.bin_file_name())
            .exists()
    }

    /// Check if a version is already installed and report if so.
    /// Returns `true` when the caller should skip installation.
    fn skip_if_installed(&self, resolved: &str) -> Result<bool> {
        let version_dir = self.version_dir(resolved);
        if self.is_installed(&version_dir) {
            crate::core::report::report(format!(
                "{} {} is already installed",
                self.name(),
                resolved
            ));
            return Ok(true);
        }
        Ok(false)
    }

    // ─── Optional overrides ───

    fn list_remote_versions(&self) -> Result<Vec<String>> {
        bail!("Remote version listing is not supported for this language")
    }

    fn post_install(&self, _version: &str) -> Result<()> {
        Ok(())
    }

    fn post_switch(&self, _version: &str) -> Result<()> {
        Ok(())
    }

    /// Extra PATH entries for the global `current` symlink.
    fn env_extra_paths(&self) -> Vec<PathBuf> {
        self.env_extra_paths_at(&self.current_link())
    }

    /// Extra PATH entries for a concrete installed version.
    fn env_extra_paths_for(&self, version: &str) -> Vec<PathBuf> {
        self.env_extra_paths_at(&self.version_dir(version))
    }

    fn env_extra_paths_at(&self, _root: &Path) -> Vec<PathBuf> {
        vec![]
    }

    /// Extra environment variables for the global `current` symlink.
    fn env_extra_vars(&self) -> Vec<(&'static str, PathBuf)> {
        self.env_extra_vars_at(&self.current_link())
    }

    /// Extra environment variables for a concrete installed version.
    fn env_extra_vars_for(&self, version: &str) -> Vec<(&'static str, PathBuf)> {
        self.env_extra_vars_at(&self.version_dir(version))
    }

    fn env_extra_vars_at(&self, _root: &Path) -> Vec<(&'static str, PathBuf)> {
        vec![]
    }

    /// Environment variable names managed by this language, independent of version.
    fn env_var_names(&self) -> Vec<&'static str> {
        self.env_extra_vars_at(Path::new(""))
            .into_iter()
            .map(|(name, _)| name)
            .collect()
    }

    /// Environment variable holding the active (project-level) version.
    fn version_env_var(&self) -> String {
        format!("LVM_{}_VERSION", self.name().to_uppercase())
    }

    fn package_manager_binary(&self) -> Option<&'static str> {
        None
    }

    /// Executable file name of the package manager, including any
    /// platform-specific extension (e.g. `npm.cmd` on Windows).
    fn package_manager_executable(&self) -> Option<String> {
        self.package_manager_binary()
            .map(|b| format!("{b}{}", std::env::consts::EXE_SUFFIX))
    }

    fn packages_dir_name(&self) -> Option<&'static str> {
        None
    }

    fn rc_version(&self) -> Result<Option<String>> {
        Ok(None)
    }

    /// Extra symlinks (e.g. `~/.lvm/bin/cargo` for Rust) that should be
    /// removed when the currently active version is uninstalled.
    fn extra_bin_links(&self) -> Vec<std::path::PathBuf> {
        vec![]
    }

    fn use_version(&self, version: &str, set_default: bool) -> Result<()> {
        let version_dir = self.version_dir(version);

        if !self.is_installed(&version_dir) {
            bail!("{} {version} is not installed", self.name());
        }

        fslink::use_version_symlinks(
            &version_dir,
            &self.current_link(),
            &self.bin_link(),
            &self.current_bin_dir().join(self.bin_file_name()),
        )?;

        self.post_switch(version)?;

        if set_default {
            alias::set_default_version(self.name(), version)
                .context("Failed to write default config")?;
        }

        report(format!("Switched to {} {version}!", self.name()));
        Ok(())
    }

    // ─── Default implementations (identical for Node/Go) ───

    fn list_installed(&self) -> Result<Vec<String>> {
        let dir = self.lvm_dir();
        let prefix = self.version_prefix();

        if !dir.exists() {
            return Ok(Vec::new());
        }

        let read_dir = match fs::read_dir(&dir) {
            Ok(r) => r,
            Err(e) => {
                report(format!("Warning: failed to read {}: {e}", dir.display()));
                return Ok(Vec::new());
            }
        };
        let mut versions = Vec::new();
        for entry in read_dir {
            let entry = match entry {
                Ok(e) => e,
                Err(e) => {
                    report(format!("Warning: skipping entry: {e}"));
                    continue;
                }
            };
            if entry.file_type().is_ok_and(|t| t.is_dir())
                && let Some(name) = entry.file_name().to_str()
                && let Some(ver) = name.strip_prefix(prefix)
                && self.is_installed(&entry.path())
            {
                versions.push(ver.to_string());
            }
        }
        versions.sort_by(|a, b| compare_versions(a, b));
        Ok(versions)
    }

    fn format_installed(&self, versions: &[String]) -> Result<Vec<String>> {
        Ok(fslink::format_installed_versions(
            self.version_prefix(),
            self.current_version()?.as_deref(),
            alias::get_default_version(self.name())?.as_deref(),
            versions,
        ))
    }

    /// Version activated by the global `current` symlink, ignoring shell overrides.
    fn global_current_version(&self) -> Result<Option<String>> {
        let link = self.current_link();
        match fs::read_link(&link) {
            Ok(target) if target.exists() => {
                let dir_name = target
                    .file_name()
                    .and_then(|n| n.to_str())
                    .map(|s| self.strip_version_prefix(s).to_string());
                Ok(dir_name)
            }
            _ => Ok(None),
        }
    }

    /// Active version in this shell. A project-level `LVM_<LANG>_VERSION`
    /// override wins over the global symlink; `system` means no LVM version.
    fn current_version(&self) -> Result<Option<String>> {
        if let Ok(raw) = std::env::var(self.version_env_var()) {
            let raw = raw.trim();
            if raw == config::SYSTEM_VERSION_KEYWORD {
                return Ok(None);
            }
            if !raw.is_empty() {
                return Ok(Some(self.strip_version_prefix(raw).to_string()));
            }
        }
        self.global_current_version()
    }

    fn uninstall(&self, version: &str) -> Result<()> {
        let version = self.strip_version_prefix(version);
        fslink::uninstall_version(
            &self.version_dir(version),
            &self.current_link(),
            &self.bin_link(),
            &self.extra_bin_links(),
            self.global_current_version()?.as_deref(),
            version,
        )
        .with_context(|| format!("Failed to uninstall {} version", self.name()))
    }

    fn binary_path(&self, version: &str) -> Result<String> {
        let version = self.strip_version_prefix(version);
        let version_dir = self.version_dir(version);
        let bin = self
            .version_bin_dir(&version_dir)
            .join(self.bin_file_name());
        if bin.exists() {
            Ok(bin.to_string_lossy().to_string())
        } else {
            bail!("{version} is not installed")
        }
    }
}
