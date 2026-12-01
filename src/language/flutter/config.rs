use std::env;

crate::define_env_once!(
    flutter_mirror,
    "LVM_FLUTTER_MIRROR",
    "https://storage.googleapis.com/flutter_infra_release/releases"
);

const FLUTTER_EXT: &str = "zip";

pub(crate) fn tarball_filename(version: &str, os: &str, _arch: &str) -> String {
    format!("flutter_{os}_{version}-stable.{FLUTTER_EXT}")
}

pub(crate) fn download_url(version: &str, os: &str, _arch: &str) -> String {
    format!(
        "{}/stable/{}/flutter_{}_{}-stable.{FLUTTER_EXT}",
        flutter_mirror(),
        os,
        os,
        version,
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

pub(crate) fn releases_url() -> String {
    format!("{}/releases_{}.json", flutter_mirror(), target_os())
}

pub(crate) fn flutter_versions_cache_filename() -> &'static str {
    "flutter-versions.json"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arch_mapping_matches_flutter_release_names() {
        assert_eq!(arch_name("aarch64"), "arm64");
        assert_eq!(arch_name("x86_64"), "x64");
    }

    #[test]
    fn download_url_and_filename_match_flutter_release_layout() {
        assert_eq!(
            tarball_filename("3.29.0", "macos", "x64"),
            "flutter_macos_3.29.0-stable.zip"
        );
        let url = download_url("3.29.0", "windows", "x64");
        assert!(
            url.ends_with("/stable/windows/flutter_windows_3.29.0-stable.zip"),
            "{url}"
        );
    }

    #[test]
    fn releases_url_uses_the_current_os() {
        let url = releases_url();
        assert!(
            url.ends_with(&format!("/releases_{}.json", target_os())),
            "{url}"
        );
    }
}
