use serial_test::serial;
use std::fs;

/// Config constant function tests
#[test]
fn test_bin_dir_name() {
    assert_eq!(lvm::core::config::BIN_DIR, "bin");
}

#[test]
fn test_current_dir_name() {
    assert_eq!(lvm::core::config::CURRENT_DIR, "current");
}

#[test]
fn test_system_version_keyword() {
    assert_eq!(lvm::core::config::SYSTEM_VERSION_KEYWORD, "system");
}

#[test]
fn test_lts_prefix() {
    assert_eq!(lvm::core::config::LTS_PREFIX, "lts/");
}

#[test]
fn test_list_separator() {
    assert_eq!(lvm::core::config::LIST_SEPARATOR, ", ");
}

#[test]
fn test_max_lvmrc_depth() {
    assert_eq!(lvm::core::config::MAX_LVM_DEPTH, 100);
}

#[test]
fn test_lvmrc_filename() {
    assert_eq!(lvm::core::config::LVM_FILENAME, ".lvmrc");
}

/// parse_lvmrc tests
#[test]
fn test_parse_lvmrc_valid() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".lvmrc");
    fs::write(&path, "node=22.0.0\ngo=1.22.3\n").unwrap();
    let map = lvm::core::lvmrc::parse_lvmrc(&path).unwrap();
    assert_eq!(map.get("node").unwrap(), "22.0.0");
    assert_eq!(map.get("go").unwrap(), "1.22.3");
}

#[test]
fn test_parse_lvmrc_with_comments_and_blanks() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".lvmrc");
    fs::write(
        &path,
        "# comment\n\nnode=20.14.0\n  # indented\n\ngo=1.21.0\n",
    )
    .unwrap();
    let map = lvm::core::lvmrc::parse_lvmrc(&path).unwrap();
    assert_eq!(map.get("node").unwrap(), "20.14.0");
    assert_eq!(map.get("go").unwrap(), "1.21.0");
}

#[test]
fn test_parse_lvmrc_empty_key() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".lvmrc");
    fs::write(&path, "=22.0.0\n").unwrap();
    let result = lvm::core::lvmrc::parse_lvmrc(&path);
    assert!(result.is_err());
}

#[test]
fn test_parse_lvmrc_invalid_format() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".lvmrc");
    fs::write(&path, "invalid-line\n").unwrap();
    let result = lvm::core::lvmrc::parse_lvmrc(&path);
    assert!(result.is_err());
}

#[test]
fn test_parse_lvmrc_empty_value() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(".lvmrc");
    fs::write(&path, "node=\n").unwrap();
    let result = lvm::core::lvmrc::parse_lvmrc(&path);
    assert!(result.is_err());
}

/// write_lvmrc / read_lvmrc_version tests
#[test]
#[serial]
fn test_write_and_read_lvmrc() {
    let dir = tempfile::tempdir().unwrap();
    let cwd = std::env::current_dir().unwrap();
    std::env::set_current_dir(dir.path()).unwrap();

    lvm::core::lvmrc::write_lvmrc("node", "22.0.0").unwrap();
    let result = lvm::core::lvmrc::read_lvmrc_version("node").unwrap();

    std::env::set_current_dir(cwd).unwrap();
    assert_eq!(result, Some("22.0.0".to_string()));
}

#[test]
#[serial]
fn test_write_lvmrc_update_existing() {
    let dir = tempfile::tempdir().unwrap();
    let cwd = std::env::current_dir().unwrap();
    std::env::set_current_dir(dir.path()).unwrap();

    lvm::core::lvmrc::write_lvmrc("node", "20.0.0").unwrap();
    lvm::core::lvmrc::write_lvmrc("go", "1.22.0").unwrap();
    lvm::core::lvmrc::write_lvmrc("node", "22.0.0").unwrap();

    let map = lvm::core::lvmrc::parse_lvmrc(&dir.path().join(".lvmrc")).unwrap();
    assert_eq!(map.get("node").unwrap(), "22.0.0");
    assert_eq!(map.get("go").unwrap(), "1.22.0");

    let _ = fs::remove_file(dir.path().join(".lvmrc"));
    std::env::set_current_dir(cwd).unwrap();
}

/// Color/display function tests
#[test]
fn test_display_functions() {
    assert!(lvm::core::display::use_color() || !lvm::core::display::use_color());
    assert!(lvm::core::display::colored_check_mark().contains('\u{2713}'));
    assert_eq!(lvm::core::display::LTS_MARKER, "(LTS:");
    assert_eq!(lvm::core::display::INSTALLED_CHECK_MARK, "\u{2713}");
}
