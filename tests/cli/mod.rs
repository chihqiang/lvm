use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use tempfile::TempDir;

fn lvm_bin() -> &'static str {
    env!("CARGO_BIN_EXE_lvm")
}

fn lvm_home(temp: &TempDir) -> PathBuf {
    temp.path().join("lvm")
}

fn write_fake_version(temp: &TempDir, language: &str, version_dir: &str, exe: &str) {
    let dir = lvm_home(temp).join(language).join(version_dir).join("bin");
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
        .env_remove("LVM_PATH_PREFIX");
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
    assert!(out.contains("v20.0.0/bin"), "{out}");
    assert!(!lvm_home(&temp).join("current").join("node").exists());
    assert!(!lvm_home(&temp).join("aliases").join("node").exists());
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
    let bin_prefix = format!(
        "export LVM_PATH_PREFIX='{}:",
        lvm_home(&temp).join("bin").display()
    );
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
    assert!(out.contains("export JAVA_HOME='"), "{out}");
    assert!(out.contains("java/17.0.0"), "{out}");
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
    assert!(
        out.contains("export PUB_CACHE='") && out.contains("dart/3.0.0/pub-cache"),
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
    let legacy_bin = lvm_home(&temp).join("bin");
    assert!(
        out.contains(&format!("'{}'", legacy_bin.display())),
        "system must strip legacy bin: {out}"
    );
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
        .env_remove("LVM_PATH_PREFIX")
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
fn use_shell_resolves_alias_names_from_lvmrc() {
    let temp = TempDir::new().unwrap();
    write_fake_version(&temp, "node", "v20.0.0", "node");
    let aliases = lvm_home(&temp).join("aliases").join("node");
    fs::create_dir_all(&aliases).unwrap();
    fs::write(aliases.join("team"), "20.0.0").unwrap();

    let project = temp.path().join("project");
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join(".lvmrc"), "node=team\n").unwrap();

    let output = run(&temp, &project, &["use", "--shell", "bash"]);
    assert!(
        output.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&output.stderr)
    );

    let out = stdout(&output);
    assert!(out.contains("export LVM_NODE_VERSION='20.0.0'"), "{out}");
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
        .env_remove("LVM_PATH_PREFIX")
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
        .env_remove("LVM_PATH_PREFIX")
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
        .env_remove("LVM_PATH_PREFIX")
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
