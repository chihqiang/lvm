use std::env;
crate::define_env_once!(
    rust_mirror,
    "LVM_RUST_MIRROR",
    "https://static.rust-lang.org/dist"
);

pub(crate) fn download_url(version: &str, target: &str) -> String {
    format!("{}/rust-{version}-{target}.tar.gz", rust_mirror(),)
}

pub(crate) fn tarball_filename(version: &str, target: &str) -> String {
    format!("rust-{version}-{target}.tar.gz")
}

fn os_target(system_os: &str) -> &str {
    match system_os {
        "macos" => "apple-darwin",
        "linux" => "unknown-linux-gnu",
        "windows" => "pc-windows-msvc",
        other => other,
    }
}

fn arch_target(system_arch: &str) -> &str {
    match system_arch {
        "aarch64" => "aarch64",
        "x86_64" => "x86_64",
        "x86" => "i686",
        other => other,
    }
}

pub(crate) fn target_triple(os: &str, arch: &str) -> String {
    format!("{}-{}", arch_target(arch), os_target(os))
}

pub(crate) fn target_os() -> &'static str {
    env::consts::OS
}

pub(crate) fn target_arch() -> &'static str {
    env::consts::ARCH
}

pub(crate) fn rust_versions_cache_filename() -> &'static str {
    "rust-versions.json"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn target_triple_matches_rust_dist_names() {
        assert_eq!(target_triple("linux", "x86_64"), "x86_64-unknown-linux-gnu");
        assert_eq!(
            target_triple("linux", "aarch64"),
            "aarch64-unknown-linux-gnu"
        );
        assert_eq!(target_triple("macos", "x86_64"), "x86_64-apple-darwin");
        assert_eq!(target_triple("macos", "aarch64"), "aarch64-apple-darwin");
        assert_eq!(target_triple("windows", "x86_64"), "x86_64-pc-windows-msvc");
        assert_eq!(target_triple("windows", "x86"), "i686-pc-windows-msvc");
    }

    #[test]
    fn download_url_and_filename_match_dist_layout() {
        assert_eq!(
            tarball_filename("1.82.0", "x86_64-unknown-linux-gnu"),
            "rust-1.82.0-x86_64-unknown-linux-gnu.tar.gz"
        );
        assert!(
            download_url("1.82.0", "aarch64-apple-darwin")
                .ends_with("/rust-1.82.0-aarch64-apple-darwin.tar.gz")
        );
    }
}
