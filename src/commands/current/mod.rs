use lvm::core::config;
use lvm::language::LanguageRegistry;

use crate::commands::{get_language, output};
use anyhow::Result;

/// Show the currently active version
pub(crate) fn current(registry: &LanguageRegistry, language: &str) -> Result<()> {
    let lang = get_language(registry, language)?;
    let prefix = lang.version_prefix();

    // Distinguish project-level overrides from the global symlink so the
    // output matches what the current shell actually resolves.
    if let Ok(raw) = std::env::var(lang.version_env_var()) {
        let raw = raw.trim();
        if raw == config::SYSTEM_VERSION_KEYWORD {
            output::info(format!("{language}: system (project)"));
            return Ok(());
        }
        if !raw.is_empty() {
            let ver = lang.strip_version_prefix(raw);
            output::info(format!("{language}: {prefix}{ver} (project)"));
            return Ok(());
        }
    }

    match lang.current_version()? {
        Some(ver) => output::info(format!("{language}: {prefix}{ver} (current)")),
        None => output::info(format!("No active version for {language}")),
    }
    Ok(())
}

/// Show current versions for all registered languages
pub(crate) fn current_all(registry: &LanguageRegistry) -> Result<()> {
    let names = registry.list_names();
    if names.is_empty() {
        output::info("No languages registered");
        return Ok(());
    }
    let mut errors = Vec::new();
    for name in names {
        if let Err(e) = current(registry, name) {
            errors.push(format!("{}: {e}", name));
        }
    }
    if !errors.is_empty() {
        anyhow::bail!("Some languages failed:\n  {}", errors.join("\n  "));
    }
    Ok(())
}
