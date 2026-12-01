use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use lvm::language::Language;
use lvm::language::node::NodeLanguage;
use tempfile::TempDir;

fn lvm_bin() -> &'static str {
    env!("CARGO_BIN_EXE_lvm")
}

fn lvm_home(temp: &TempDir) -> PathBuf {
    temp.path().join("lvm")
}

fn version_path(temp: &TempDir, language: &str, version_dir: &str) -> PathBuf {
    lvm_home(temp).join(language).join(version_dir)
}

/// Directory holding the executables of a fake install, mirroring the real
/// archive layout (Node.js keeps `node.exe` at the version root on Windows).
fn fake_bin_dir(temp: &TempDir, language: &str, version_dir: &str) -> PathBuf {
    let base = version_path(temp, language, version_dir);
    match language {
        "node" => match NodeLanguage.bin_subdir() {
            "" => base,
            sub => base.join(sub),
        },
        _ => base.join("bin"),
    }
}

fn write_fake_version(temp: &TempDir, language: &str, version_dir: &str, exe: &str) {
    let dir = fake_bin_dir(temp, language, version_dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join(format!("{exe}{}", std::env::consts::EXE_SUFFIX)),
        b"",
    )
    .unwrap();
}

fn command(temp: &TempDir, cwd: &Path) -> Command {
    let mut command = Command::new(lvm_bin());
    command
        .current_dir(cwd)
        .env("XDG_DATA_HOME", temp.path())
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env_remove("LVM_NODE_VERSION")
        .env_remove("LVM_JAVA_VERSION")
        .env_remove("LVM_BASE_INIT")
        .env_remove("LVM_INIT");
    command
}

fn run(temp: &TempDir, cwd: &Path, args: &[&str]) -> Output {
    command(temp, cwd).args(args).output().unwrap()
}

fn stdout(output: &Output) -> String {
    String::from_utf8_lossy(&output.stdout).into_owned()
}

#[test]
fn use_shell_exports_project_version_without_touching_global_symlinks() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=20.0.0\n").unwrap();

    let output = run(&temp, &project, &["use", "--shell", "bash"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let out = stdout(&output);
    assert!(out.contains("export LVM_NODE_VERSION='20.0.0'"), "{out}");
    let bin_dir = fake_bin_dir(&temp, "node", "v20.0.0");
    assert!(out.contains(&bin_dir.display().to_string()), "{out}");
    assert!(!lvm_home(&temp).join("current").join("node").exists());
}

#[test]
fn use_reset_clears_project_overrides() {
    let temp = TempDir::new().unwrap();
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();

    let output = run(&temp, &project, &["use", "--reset", "--shell", "bash"]);
    assert!(output.status.success());

    let out = stdout(&output);
    assert!(out.contains("unset LVM_NODE_VERSION"), "{out}");
    // Reset falls back to the global environment, keeping the legacy bin
    // directory as the last PATH entry.
    let bin_prefix = format!("export PATH='{}:", lvm_home(&temp).join("bin").display());
    assert!(out.contains(&bin_prefix), "{out}");
}

#[test]
fn current_prefers_project_env_version() {
    let temp = TempDir::new().unwrap();
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();

    let output = command(&temp, &project)
        .env("LVM_NODE_VERSION", "20.0.0")
        .args(["current", "node"])
        .output()
        .unwrap();
    assert!(output.status.success());

    assert!(
        stdout(&output).contains("node: v20.0.0 (project)"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn use_shell_falls_back_when_project_version_is_missing() {
    let temp = TempDir::new().unwrap();
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=99.0.0\n").unwrap();

    let output = run(&temp, &project, &["use", "--shell", "bash"]);
    assert!(output.status.success());

    let out = stdout(&output);
    assert!(!out.contains("LVM_NODE_VERSION='99.0.0'"), "{out}");
    assert!(out.contains("unset LVM_NODE_VERSION"), "{out}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("not installed"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn use_shell_exports_language_home_variables() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "java", "17.0.0", "java");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "java=17.0.0\n").unwrap();

    let output = run(&temp, &project, &["use", "--shell", "bash"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let out = stdout(&output);
    assert!(out.contains("export LVM_JAVA_VERSION='17.0.0'"), "{out}");
    let java_home = version_path(&temp, "java", "17.0.0");
    assert!(
        out.contains(&format!("export JAVA_HOME='{}'", java_home.display())),
        "{out}"
    );
}

#[test]
fn global_use_save_ignores_project_env_override() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    write_fake_version(&temp, "node", "v22.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=20.0.0\n").unwrap();

    let output = command(&temp, &project)
        .env("LVM_NODE_VERSION", "20.0.0")
        .args(["use", "node", "22.0.0", "--save"])
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let lvmrc = fs::read_to_string(project.join(".lvmrc")).unwrap();
    assert_eq!(lvmrc, "node=22.0.0\n");
}

#[test]
fn use_shell_does_not_clobber_shared_pub_cache() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "dart", "3.0.0", "dart");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "dart=3.0.0\n").unwrap();

    let output = run(&temp, &project, &["use", "--shell", "bash"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let out = stdout(&output);
    let pub_cache = version_path(&temp, "dart", "3.0.0").join("pub-cache");
    assert!(
        out.contains(&format!("export PUB_CACHE='{}'", pub_cache.display())),
        "{out}"
    );
    assert!(
        !out.contains("export PUB_CACHE=\"$LVM_BASE_PUB_CACHE\""),
        "{out}"
    );
}

#[cfg(unix)]
#[test]
fn env_includes_only_globally_active_languages() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    // java is installed but not globally active: its variables still need a
    // snapshot so project switches can be undone.
    write_fake_version(&temp, "java", "17.0.0", "java");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();

    let current_dir = lvm_home(&temp).join("current");
    fs::create_dir_all(&current_dir).unwrap();
    std::os::unix::fs::symlink(
        lvm_home(&temp).join("node").join("v20.0.0"),
        current_dir.join("node"),
    )
    .unwrap();

    let output = run(&temp, &project, &["env"]);
    assert!(output.status.success());

    let out = stdout(&output);
    assert!(out.contains("current/node/bin"), "{out}");
    assert!(!out.contains("current/java/bin"), "{out}");
    assert!(out.contains("LVM_BASE_INIT=1"), "{out}");
    assert!(out.contains("LVM_BASE_JAVA_HOME"), "{out}");
    // go is not installed at all, so it must not appear anywhere.
    assert!(!out.contains("GOPATH"), "{out}");
    let legacy_bin = format!("{}:", lvm_home(&temp).join("bin").display());
    assert!(
        out.contains(&legacy_bin),
        "legacy bin must be a fallback: {out}"
    );
    let node_dir = format!("{}:", lvm_home(&temp).join("current/node/bin").display());
    let node_pos = out.find(&node_dir).expect("node bin missing");
    let legacy_pos = out.find(&legacy_bin).expect("legacy bin missing");
    assert!(
        node_pos < legacy_pos,
        "current dirs must precede bin: {out}"
    );
}

#[cfg(unix)]
#[test]
fn use_shell_system_override_removes_lvm_bin_from_path() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=system\n").unwrap();

    let output = run(&temp, &project, &["use", "--shell", "bash"]);
    assert!(output.status.success());

    let out = stdout(&output);
    assert!(out.contains("export LVM_NODE_VERSION='system'"), "{out}");
    // `system` relies on the generic reclaim of every entry inside LVM_HOME,
    // so the legacy bin directory is covered without a dedicated strip list.
    let home = lvm_home(&temp);
    assert!(
        out.contains(&format!("home='{}'", home.display())),
        "system must reclaim every LVM path, including legacy bin: {out}"
    );
    assert!(!out.contains(&format!("export PATH='{}", home.join("bin").display())))
}

#[test]
fn install_skips_system_entries() {
    let temp = TempDir::new().unwrap();
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=system\n").unwrap();

    let output = run(&temp, &project, &["install"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout(&output).contains("Skipping node=system"),
        "{}",
        stdout(&output)
    );
}

#[cfg(unix)]
#[test]
fn repeated_activation_does_not_duplicate_path_entries() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=20.0.0\n").unwrap();

    let lvm = lvm_bin();
    let script = format!(
        r#"
set -e
export PATH="/usr/bin:/bin"
eval "$("{lvm}" env)"
eval "$("{lvm}" use --shell bash)"
export PATH="/opt/injected:$PATH"
eval "$("{lvm}" use --shell bash)"
count=$(printf '%s' "$PATH" | tr ':' '\n' | grep -c 'v20.0.0/bin' || true)
echo "count=$count"
echo "head=${{PATH%%:*}}"
"#
    );

    let output = Command::new("bash")
        .args(["--noprofile", "--norc", "-c", &script])
        .current_dir(&project)
        .env("XDG_DATA_HOME", temp.path())
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env_remove("LVM_INIT")
        .env_remove("LVM_BASE_INIT")
        .env_remove("LVM_NODE_VERSION")
        .output()
        .unwrap();

    let out = stdout(&output);
    assert!(
        output.status.success(),
        "stderr: {}\nstdout: {out}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out.contains("count=1"), "duplicate PATH entries: {out}");
    assert!(
        out.contains(&format!(
            "head={}",
            lvm_home(&temp).join("node/v20.0.0/bin").display()
        )),
        "project dir must stay first: {out}"
    );
}

#[test]
fn current_reports_system_project_override() {
    let temp = TempDir::new().unwrap();
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();

    let output = command(&temp, &project)
        .env("LVM_NODE_VERSION", "system")
        .args(["current", "node"])
        .output()
        .unwrap();
    assert!(output.status.success());

    assert!(
        stdout(&output).contains("node: system (project)"),
        "{}",
        stdout(&output)
    );
}

#[cfg(unix)]
#[test]
fn hook_only_initializes_global_path_without_lvm_env() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v22.0.0", "node");
    let current_dir = lvm_home(&temp).join("current");
    fs::create_dir_all(&current_dir).unwrap();
    std::os::unix::fs::symlink(
        lvm_home(&temp).join("node").join("v22.0.0"),
        current_dir.join("node"),
    )
    .unwrap();
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=22.0.0\n").unwrap();

    let lvm = lvm_bin();
    let script = format!(
        r#"
export PATH="/usr/bin:/bin"
eval "$("{lvm}" hook --shell bash)"
__lvm_auto
echo "head=${{PATH%%:*}}"
cd "{project}"
__lvm_auto
echo "project=$LVM_NODE_VERSION"
cd "{plain}"
__lvm_auto
echo "after=${{LVM_NODE_VERSION-<unset>}}"
"#,
        project = project.display(),
        plain = temp.path().display(),
    );

    let output = Command::new("bash")
        .args(["--noprofile", "--norc", "-c", &script])
        .current_dir(temp.path())
        .env("XDG_DATA_HOME", temp.path())
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env_remove("LVM_INIT")
        .env_remove("LVM_BASE_INIT")
        .env_remove("LVM_NODE_VERSION")
        .output()
        .unwrap();

    let out = stdout(&output);
    assert!(
        output.status.success(),
        "stderr: {}\nstdout: {out}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        out.contains(&format!(
            "head={}",
            lvm_home(&temp).join("current/node/bin").display()
        )),
        "hook must initialise the global PATH: {out}"
    );
    assert!(out.contains("project=22.0.0"), "{out}");
    assert!(out.contains("after=<unset>"), "{out}");
}

#[cfg(unix)]
#[test]
fn activation_leaves_uninstalled_language_vars_untouched() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=20.0.0\n").unwrap();

    let lvm = lvm_bin();
    let script = format!(
        r#"
export PATH="/usr/bin:/bin"
export JAVA_HOME=/opt/custom-jdk
export GOPATH=/opt/custom-go
eval "$("{lvm}" env)"
eval "$("{lvm}" use --shell bash)"
echo "java=$JAVA_HOME"
echo "go=$GOPATH"
echo "has-java-snapshot=${{LVM_BASE_JAVA_HOME-<unset>}}"
"#
    );

    let output = Command::new("bash")
        .args(["--noprofile", "--norc", "-c", &script])
        .current_dir(&project)
        .env("XDG_DATA_HOME", temp.path())
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env_remove("LVM_INIT")
        .env_remove("LVM_BASE_INIT")
        .env_remove("LVM_NODE_VERSION")
        .output()
        .unwrap();

    let out = stdout(&output);
    assert!(
        output.status.success(),
        "stderr: {}\nstdout: {out}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out.contains("java=/opt/custom-jdk"), "{out}");
    assert!(out.contains("go=/opt/custom-go"), "{out}");
    assert!(out.contains("has-java-snapshot=<unset>"), "{out}");
}

#[test]
fn env_skips_languages_that_are_not_installed() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();

    let output = run(&temp, &project, &["env"]);
    assert!(output.status.success());

    let out = stdout(&output);
    for var in [
        "JAVA_HOME",
        "GOPATH",
        "PUB_CACHE",
        "DART_HOME",
        "PYTHON_HOME",
    ] {
        assert!(!out.contains(var), "{var} must not appear: {out}");
    }
}

#[cfg(unix)]
#[test]
fn hook_announces_switched_version_once() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=20.0.0\n").unwrap();

    let lvm = lvm_bin();
    let script = format!(
        r#"
export PATH="/usr/bin:/bin"
eval "$("{lvm}" hook --shell bash)"
cd "{project}"
__lvm_auto
__lvm_auto
cd "{plain}"
__lvm_auto
cd "{project}"
__lvm_auto
"#,
        project = project.display(),
        plain = temp.path().display(),
    );

    let output = Command::new("bash")
        .args(["--noprofile", "--norc", "-c", &script])
        .current_dir(temp.path())
        .env("XDG_DATA_HOME", temp.path())
        .env("HOME", temp.path())
        .env("USERPROFILE", temp.path())
        .env_remove("LVM_INIT")
        .env_remove("LVM_BASE_INIT")
        .env_remove("LVM_NODE_VERSION")
        .env_remove("LVM_ACTIVE_MESSAGE")
        .env_remove("LVM_ACTIVE_DIR")
        .output()
        .unwrap();

    let err = String::from_utf8_lossy(&output.stderr).into_owned();
    assert!(
        output.status.success(),
        "stderr: {err}\nstdout: {}",
        stdout(&output)
    );
    // One message per project entry: entering, prompt, leaving, re-entering.
    assert_eq!(
        err.matches("lvm: node 20.0.0").count(),
        2,
        "expected one notice per entry: {err}"
    );
}

#[test]
fn use_shell_exports_active_message() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=20.0.0\n").unwrap();

    let output = run(&temp, &project, &["use", "--shell", "bash"]);
    assert!(output.status.success());

    assert!(
        stdout(&output).contains("export LVM_ACTIVE_MESSAGE='node 20.0.0'"),
        "{}",
        stdout(&output)
    );
}

// ─── 命令级覆盖 ───

#[cfg(unix)]
fn set_current(temp: &TempDir, language: &str, version_dir: &str) {
    let current = lvm_home(temp).join("current");
    fs::create_dir_all(&current).unwrap();
    let link = current.join(language);
    if link.symlink_metadata().is_ok() {
        fs::remove_file(&link).unwrap();
    }
    std::os::unix::fs::symlink(lvm_home(temp).join(language).join(version_dir), link).unwrap();
}

#[cfg(unix)]
#[test]
fn list_marks_current_and_reports_empty() {
    let temp = TempDir::new().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let empty = run(&temp, &cwd, &["list", "node"]);
    assert!(empty.status.success());
    assert!(
        stdout(&empty).contains("No versions installed"),
        "{}",
        stdout(&empty)
    );

    write_fake_version(&temp, "node", "v20.0.0", "node");
    write_fake_version(&temp, "node", "v22.0.0", "node");
    set_current(&temp, "node", "v20.0.0");

    let output = run(&temp, &cwd, &["list", "node"]);
    let out = stdout(&output);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines, vec!["v20.0.0 (current)", "v22.0.0"], "{out}");
}

#[cfg(unix)]
#[test]
fn which_resolves_current_and_partial_versions() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    write_fake_version(&temp, "node", "v20.14.0", "node");
    set_current(&temp, "node", "v20.14.0");
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let current = stdout(&run(&temp, &cwd, &["which", "node"]));
    assert!(current.contains("v20.14.0"), "{current}");

    let partial = stdout(&run(&temp, &cwd, &["which", "node", "20"]));
    assert!(partial.contains("v20.14.0"), "{partial}");

    let missing = run(&temp, &cwd, &["which", "node", "99.0.0"]);
    assert!(!missing.status.success());
    assert!(
        String::from_utf8_lossy(&missing.stderr).contains("99.0.0 is not installed"),
        "{}",
        String::from_utf8_lossy(&missing.stderr)
    );
}

#[cfg(unix)]
#[test]
fn uninstall_resolves_partial_version() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    write_fake_version(&temp, "node", "v20.14.0", "node");
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let output = run(&temp, &cwd, &["uninstall", "node", "20"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!lvm_home(&temp).join("node/v20.14.0").exists());
    assert!(lvm_home(&temp).join("node/v20.0.0").exists());
}

#[cfg(unix)]
#[test]
fn uninstall_warns_when_version_is_active_in_the_shell() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    write_fake_version(&temp, "node", "v22.0.0", "node");
    set_current(&temp, "node", "v22.0.0");
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let output = command(&temp, &cwd)
        .env("LVM_NODE_VERSION", "20.0.0")
        .args(["uninstall", "node", "20.0.0"])
        .output()
        .unwrap();

    assert!(output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("active in this shell"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    // the global version must stay untouched
    assert!(lvm_home(&temp).join("node/v22.0.0").exists());
}

#[cfg(unix)]
#[test]
fn prune_keeps_newest_and_protects_current() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v18.0.0", "node");
    write_fake_version(&temp, "node", "v20.0.0", "node");
    write_fake_version(&temp, "node", "v22.0.0", "node");
    set_current(&temp, "node", "v18.0.0");
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let output = run(&temp, &cwd, &["prune", "node", "--keep", "1"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    // v22 is newest (kept), v18 is current (protected), v20 is removed
    assert!(lvm_home(&temp).join("node/v22.0.0").exists());
    assert!(lvm_home(&temp).join("node/v18.0.0").exists());
    assert!(!lvm_home(&temp).join("node/v20.0.0").exists());
}

#[test]
fn cache_dir_prints_paths_and_clear_removes_downloads() {
    let temp = TempDir::new().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let dir = run(&temp, &cwd, &["cache", "dir"]);
    assert!(dir.status.success());
    let out = stdout(&dir);
    assert!(out.contains("Downloads:"), "{out}");
    assert!(out.contains("Cache:"), "{out}");

    let downloads = lvm_home(&temp).join("downloads");
    fs::create_dir_all(&downloads).unwrap();
    fs::write(downloads.join("node.tar.gz"), b"x").unwrap();

    let clear = run(&temp, &cwd, &["cache", "clear"]);
    assert!(clear.status.success());
    assert!(stdout(&clear).contains("Cache cleared"));
    assert!(!downloads.join("node.tar.gz").exists());
}

#[test]
fn debug_prints_environment_and_registry() {
    let temp = TempDir::new().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let output = run(&temp, &cwd, &["debug"]);
    assert!(output.status.success());
    let out = stdout(&output);
    assert!(out.contains("LVM_HOME:"), "{out}");
    assert!(out.contains("Registered languages:"), "{out}");
    assert!(out.contains("node:"), "{out}");
}

#[test]
fn unknown_language_reports_available_names() {
    let temp = TempDir::new().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let output = run(&temp, &cwd, &["list", "rust2"]);
    assert!(!output.status.success());
    let err = String::from_utf8_lossy(&output.stderr);
    assert!(err.contains("Unknown language 'rust2'"), "{err}");
    assert!(err.contains("node"), "{err}");
}

#[test]
fn reset_requires_shell_and_rejects_arguments() {
    let temp = TempDir::new().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let no_shell = run(&temp, &cwd, &["use", "--reset"]);
    assert!(!no_shell.status.success());
    assert!(
        String::from_utf8_lossy(&no_shell.stderr).contains("--reset requires --shell"),
        "{}",
        String::from_utf8_lossy(&no_shell.stderr)
    );

    let with_lang = run(&temp, &cwd, &["use", "node", "--reset", "--shell", "bash"]);
    assert!(!with_lang.status.success());
    assert!(
        String::from_utf8_lossy(&with_lang.stderr).contains("--reset cannot be combined"),
        "{}",
        String::from_utf8_lossy(&with_lang.stderr)
    );
}

#[test]
fn use_skip_install_does_not_fail_or_activate() {
    let temp = TempDir::new().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();
    fs::write(cwd.join(".lvmrc"), "node=99.0.0\n").unwrap();

    let output = run(&temp, &cwd, &["use", "--skip-install"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(
        stdout(&output).contains("not installed (skipped"),
        "{}",
        stdout(&output)
    );
}

#[test]
fn install_rejects_system_version() {
    let temp = TempDir::new().unwrap();
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let output = run(&temp, &cwd, &["install", "node", "system"]);
    assert!(!output.status.success());
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("Use 'lvm use system'"),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[cfg(unix)]
#[test]
fn global_use_switches_current_symlink() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    write_fake_version(&temp, "node", "v22.0.0", "node");
    let cwd = temp.path().join("work");
    fs::create_dir_all(&cwd).unwrap();

    let output = run(&temp, &cwd, &["use", "node", "20.0.0"]);
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let link = lvm_home(&temp).join("current/node");
    let target = fs::read_link(&link).unwrap();
    assert!(target.ends_with("node/v20.0.0"), "{}", target.display());
    assert!(lvm_home(&temp).join("bin/node").symlink_metadata().is_ok());

    let reused = run(&temp, &cwd, &["use", "node", "22.0.0"]);
    assert!(
        reused.status.success(),
        "{}",
        String::from_utf8_lossy(&reused.stderr)
    );
    let target = fs::read_link(&link).unwrap();
    assert!(target.ends_with("node/v22.0.0"), "{}", target.display());
}

/// Parse (do not execute) a generated script with the target shell.
/// Skips silently when the shell is not installed on this machine.
fn check_script_parses(shell: &str, label: &str, script: &str) {
    let temp = TempDir::new().unwrap();
    let filename = if shell == "powershell" {
        "script.ps1"
    } else {
        "script"
    };
    let path = temp.path().join(filename);
    fs::write(&path, script).unwrap();

    let output = if shell == "powershell" {
        // PowerShell has no parse-only flag; use the language parser instead.
        let quoted = path.display().to_string().replace('\'', "''");
        let cmd = format!(
            "$e = $null; [System.Management.Automation.Language.Parser]::ParseFile('{quoted}', [ref]$null, [ref]$e) | Out-Null; if ($e.Count -gt 0) {{ $e | Out-String | Write-Error; exit 1 }}"
        );
        let mut result = None;
        for exe in ["pwsh", "powershell"] {
            if let Ok(o) = Command::new(exe)
                .args(["-NoProfile", "-NonInteractive", "-Command", &cmd])
                .output()
            {
                result = Some(o);
                break;
            }
        }
        match result {
            Some(o) => o,
            None => return,
        }
    } else {
        match Command::new(shell).arg("-n").arg(&path).output() {
            Ok(o) => o,
            Err(_) => return,
        }
    };

    assert!(
        output.status.success(),
        "{label} does not parse in {shell}:\n{}\n--- script ---\n{script}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
fn generated_scripts_parse_in_their_shell() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=20.0.0\n").unwrap();

    // `lvm hook` only exists for PowerShell on Windows.
    let shells: &[&str] = if cfg!(windows) {
        &["powershell"]
    } else {
        &["bash", "zsh", "fish", "powershell"]
    };

    for &shell in shells {
        let hook = run(&temp, &project, &["hook", "--shell", shell]);
        assert!(hook.status.success(), "{shell} hook failed");
        check_script_parses(shell, "hook", &stdout(&hook));

        let activation = run(&temp, &project, &["use", "--shell", shell]);
        assert!(activation.status.success(), "{shell} activation failed");
        check_script_parses(shell, "activation", &stdout(&activation));

        let reset = run(&temp, &project, &["use", "--reset", "--shell", shell]);
        assert!(reset.status.success(), "{shell} reset failed");
        check_script_parses(shell, "reset", &stdout(&reset));
    }

    // The auto-detecting hook and `lvm env` emit POSIX shell code; on Windows
    // `lvm env` prints cmd.exe syntax and the auto hook is unsupported.
    if !cfg!(windows) {
        for shell in ["bash", "zsh"] {
            check_script_parses(
                shell,
                "auto hook",
                &stdout(&run(&temp, &project, &["hook"])),
            );
            check_script_parses(shell, "env", &stdout(&run(&temp, &project, &["env"])));
        }
    }
}
