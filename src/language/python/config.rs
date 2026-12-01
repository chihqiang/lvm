use std::env;

crate::define_env_once!(python_tag, "LVM_PYTHON_TAG", "20260623");
crate::define_env_once!(
    download_base,
    "LVM_PYTHON_MIRROR",
    "https://github.com/astral-sh/python-build-standalone/releases/download"
);

pub(crate) fn download_url(version: &str, os: &str, arch: &str, ext: &str) -> String {
    let tag = python_tag();
    format!(
        "{}/{}/cpython-{version}+{tag}-{arch}-{os}-install_only.{ext}",
        download_base(),
        tag,
    )
}

pub(crate) fn tarball_filename(version: &str, os: &str, arch: &str, ext: &str) -> String {
    let tag = python_tag();
    format!("cpython-{version}+{tag}-{arch}-{os}-install_only.{ext}")
}

fn os_name(system_os: &str) -> &str {
    match system_os {
        "macos" => "apple-darwin",
        "linux" => "unknown-linux-gnu",
        "windows" => "pc-windows-msvc",
        other => other,
    }
}

fn arch_name(system_arch: &str) -> &str {
    match system_arch {
        "aarch64" => "aarch64",
        "x86_64" => "x86_64",
        "x86" => "i686",
        other => other,
    }
}

pub(crate) fn target_os() -> &'static str {
    os_name(env::consts::OS)
}

pub(crate) fn target_arch() -> &'static str {
    arch_name(env::consts::ARCH)
}

pub(crate) fn python_versions_cache_filename() -> &'static str {
    "python-versions.txt"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_and_arch_mapping_matches_standalone_targets() {
        assert_eq!(os_name("macos"), "apple-darwin");
        assert_eq!(os_name("linux"), "unknown-linux-gnu");
        assert_eq!(os_name("windows"), "pc-windows-msvc");
        assert_eq!(arch_name("aarch64"), "aarch64");
        assert_eq!(arch_name("x86_64"), "x86_64");
        assert_eq!(arch_name("x86"), "i686");
    }

    #[test]
    fn tarball_filename_embeds_tag_and_target() {
        let tag = python_tag();
        assert_eq!(
            tarball_filename("3.12.4", "apple-darwin", "aarch64", "tar.gz"),
            format!("cpython-3.12.4+{tag}-aarch64-apple-darwin-install_only.tar.gz")
        );
    }

    #[test]
    fn download_url_points_at_the_same_asset_name() {
        let tag = python_tag();
        let url = download_url("3.12.4", "unknown-linux-gnu", "x86_64", "tar.gz");
        assert!(
            url.ends_with(&format!(
                "/{tag}/cpython-3.12.4+{tag}-x86_64-unknown-linux-gnu-install_only.tar.gz"
            )),
            "{url}"
        );
    }
}
