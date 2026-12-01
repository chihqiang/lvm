crate::define_env_once!(
    kotlin_mirror,
    "LVM_KOTLIN_MIRROR",
    "https://github.com/JetBrains/kotlin/releases/download"
);

pub(crate) fn download_url(version: &str) -> String {
    format!(
        "{}/v{}/kotlin-compiler-{}.zip",
        kotlin_mirror(),
        version,
        version,
    )
}

pub(crate) fn tarball_filename(version: &str) -> String {
    format!("kotlin-compiler-{}.zip", version)
}

pub(crate) fn kotlin_versions_cache_filename() -> &'static str {
    "kotlin-versions.json"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn download_url_and_filename_match_compiler_layout() {
        assert_eq!(tarball_filename("2.0.21"), "kotlin-compiler-2.0.21.zip");
        assert!(
            download_url("2.0.21").ends_with("/v2.0.21/kotlin-compiler-2.0.21.zip"),
            "{}",
            download_url("2.0.21")
        );
    }
}
