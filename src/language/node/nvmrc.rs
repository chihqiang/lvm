use anyhow::{Context, Result};

pub fn read_nvmrc() -> Result<Option<String>> {
    let path = match crate::core::lvmrc::find_rc_file(".nvmrc") {
        Some(p) => p,
        None => return Ok(None),
    };
    let text = std::fs::read_to_string(&path)
        .with_context(|| format!("Failed to read {}", path.display()))?;
    let version = text.lines().find_map(|l| {
        let l = l.trim();
        if l.is_empty() || l.starts_with('#') {
            return None;
        }
        Some(l.to_string())
    });
    Ok(version)
}

pub fn resolve_nvmrc_version(raw: &str) -> Result<String> {
    let v = raw.trim();
    if v == "node" {
        return super::NodeLanguage::fetch_latest_version();
    }
    if v == "--lts" || v == "lts/*" {
        return super::lts::resolve_lts("*");
    }
    if let Some(desc) = v.strip_prefix("lts/") {
        return super::lts::resolve_lts(desc);
    }
    Ok(v.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serial_test::serial;

    #[test]
    fn resolve_passes_version_like_values_through() {
        assert_eq!(resolve_nvmrc_version("20.14.0").unwrap(), "20.14.0");
        assert_eq!(resolve_nvmrc_version(" 22 ").unwrap(), "22");
        assert_eq!(resolve_nvmrc_version("v20.14.0").unwrap(), "v20.14.0");
    }

    #[test]
    #[serial]
    fn read_nvmrc_skips_blank_and_comment_lines() {
        let dir = tempfile::tempdir().unwrap();
        let cwd = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir.path()).unwrap();
        std::fs::write(".nvmrc", "# pinned\n\n20.14.0\n22\n").unwrap();
        let result = read_nvmrc();
        std::env::set_current_dir(cwd).unwrap();
        assert_eq!(result.unwrap().as_deref(), Some("20.14.0"));
    }

    #[test]
    #[serial]
    fn read_nvmrc_returns_none_without_file() {
        let dir = tempfile::tempdir().unwrap();
        let cwd = std::env::current_dir().unwrap();
        std::env::set_current_dir(dir.path()).unwrap();
        let result = read_nvmrc();
        std::env::set_current_dir(cwd).unwrap();
        assert_eq!(result.unwrap(), None);
    }
}
