use std::env;

crate::define_env_once!(
    dart_mirror,
    "LVM_DART_MIRROR",
    "https://storage.googleapis.com/dart-archive"
);

const DART_EXT: &str = "zip";

pub(crate) fn tarball_filename(version: &str, os: &str, arch: &str) -> String {
    // The upstream tarball name contains no version, so embed it in the local
    // cache filename to avoid different versions sharing one cache entry.
    format!("dartsdk-{version}-{os}-{arch}-release.{DART_EXT}")
}

pub(crate) fn download_url(version: &str, os: &str, arch: &str) -> String {
    format!(
        "{}/channels/stable/release/{version}/sdk/dartsdk-{os}-{arch}-release.{DART_EXT}",
        dart_mirror()
    )
}

fn arch_name(system_arch: &str) -> &str {
    match system_arch {
        "aarch64" => "arm64",
        "x86_64" => "x64",
        other => other,
    }
}

pub(crate) fn target_os() -> &'static str {
    env::consts::OS
}

pub(crate) fn target_arch() -> &'static str {
    arch_name(env::consts::ARCH)
}

pub(crate) fn dart_versions_cache_filename() -> &'static str {
    "dart-versions.txt"
}

pub(crate) fn dart_latest_version_cache_filename() -> &'static str {
    "dart-latest-version.json"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arch_mapping_matches_dart_sdk_names() {
        assert_eq!(arch_name("aarch64"), "arm64");
        assert_eq!(arch_name("x86_64"), "x64");
        assert_eq!(arch_name("other"), "other");
    }

    #[test]
    fn download_url_and_filename_match_dart_sdk_layout() {
        assert_eq!(
            tarball_filename("3.6.0", "macos", "arm64"),
            "dartsdk-3.6.0-macos-arm64-release.zip"
        );
        let url = download_url("3.6.0", "linux", "x64");
        assert!(
            url.ends_with("/channels/stable/release/3.6.0/sdk/dartsdk-linux-x64-release.zip"),
            "{url}"
        );
    }
}
