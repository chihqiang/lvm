use std::env;

crate::define_env_once!(
    java_mirror,
    "LVM_JAVA_MIRROR",
    "https://api.adoptium.net/v3"
);

fn os_name(system_os: &str) -> &str {
    match system_os {
        "macos" => "mac",
        "linux" => "linux",
        "windows" => "windows",
        other => other,
    }
}

fn arch_name(system_arch: &str) -> &str {
    match system_arch {
        "aarch64" => "aarch64",
        "x86_64" => "x64",
        "x86" => "x86",
        other => other,
    }
}

pub(crate) fn target_os() -> &'static str {
    os_name(env::consts::OS)
}

pub(crate) fn target_arch() -> &'static str {
    arch_name(env::consts::ARCH)
}

pub(crate) fn java_versions_cache_filename() -> &'static str {
    "java-versions.txt"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn os_and_arch_mapping_matches_adoptium_api() {
        assert_eq!(os_name("macos"), "mac");
        assert_eq!(os_name("linux"), "linux");
        assert_eq!(os_name("windows"), "windows");
        assert_eq!(arch_name("aarch64"), "aarch64");
        assert_eq!(arch_name("x86_64"), "x64");
        assert_eq!(arch_name("x86"), "x86");
    }
}
