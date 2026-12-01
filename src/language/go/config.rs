use std::env;

crate::define_env_once!(go_mirror, "LVM_GO_MIRROR", "https://go.dev/dl");

pub(crate) fn tarball_filename(version: &str, os: &str, arch: &str, ext: &str) -> String {
    format!("go{version}.{os}-{arch}.{ext}")
}

pub(crate) fn download_url(mirror: &str, version: &str, os: &str, arch: &str, ext: &str) -> String {
    format!("{mirror}/go{version}.{os}-{arch}.{ext}")
}

fn os_name(system_os: &str) -> &str {
    match system_os {
        "macos" => "darwin",
        "linux" => "linux",
        "windows" => "windows",
        other => other,
    }
}

fn arch_name(system_arch: &str) -> &str {
    match system_arch {
        "aarch64" => "arm64",
        "x86_64" => "amd64",
        "x86" => "386",
        other => other,
    }
}

pub(crate) fn target_os() -> &'static str {
    os_name(env::consts::OS)
}

pub(crate) fn target_arch() -> &'static str {
    arch_name(env::consts::ARCH)
}

pub(crate) fn go_packages_bin_path() -> (&'static str, &'static str) {
    ("packages", "bin")
}

pub(crate) fn go_versions_cache_filename() -> &'static str {
    "go-versions.json"
}

pub(crate) fn go_versions_query_suffix() -> &'static str {
    "/?mode=json&include=all"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_and_arch_mapping_matches_go_release_names() {
        assert_eq!(os_name("macos"), "darwin");
        assert_eq!(os_name("linux"), "linux");
        assert_eq!(os_name("windows"), "windows");
        assert_eq!(os_name("freebsd"), "freebsd");
        assert_eq!(arch_name("aarch64"), "arm64");
        assert_eq!(arch_name("x86_64"), "amd64");
        assert_eq!(arch_name("x86"), "386");
        assert_eq!(arch_name("riscv64"), "riscv64");
    }

    #[test]
    fn download_url_and_filename_match_go_layout() {
        assert_eq!(
            tarball_filename("1.24.0", "darwin", "arm64", "tar.gz"),
            "go1.24.0.darwin-arm64.tar.gz"
        );
        assert_eq!(
            download_url("https://go.dev/dl", "1.24.0", "linux", "amd64", "tar.gz"),
            "https://go.dev/dl/go1.24.0.linux-amd64.tar.gz"
        );
        assert_eq!(
            download_url("https://go.dev/dl", "1.24.0", "windows", "386", "zip"),
            "https://go.dev/dl/go1.24.0.windows-386.zip"
        );
    }
}
