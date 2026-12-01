# lvm

A multi-runtime version manager written in Rust. Cross-platform single binary, unified management of **Node.js, Go, Java, Python, Dart, Flutter, Kotlin, and Rust** versions, supports global/project automatic switching, built-in mirror acceleration, and environment isolation with no system pollution.

[![Check](https://github.com/chihqiang/lvm/actions/workflows/check.yml/badge.svg)](https://github.com/chihqiang/lvm/actions/workflows/check.yml)
[![HitCount](https://views.whatilearened.today/views/github/chihqiang/lvm.svg)](https://github.com/chihqiang/lvm)
[![lvm version](https://img.shields.io/github/v/release/chihqiang/lvm?color=yellow)](https://github.com/chihqiang/lvm/releases)
[![Rust](https://img.shields.io/badge/rust-stable-blue.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/github/license/chihqiang/lvm)](https://github.com/chihqiang/lvm)
[![Last commit](https://img.shields.io/github/last-commit/chihqiang/lvm)](https://github.com/chihqiang/lvm)

**Language**: [中文](README_zh.md)

## Installation

```bash
curl -fsSL https://raw.githubusercontent.com/chihqiang/lvm/main/install.sh | bash
```

The script automatically detects the system architecture, downloads the corresponding binary, and installs it to `/usr/local/bin/lvm`.

Alternatively, manually download the binary for your platform from [Releases](https://github.com/chihqiang/lvm/releases) and place it in your PATH.

## Uninstallation

Remove the binary and the data directory:

```bash
rm /usr/local/bin/lvm
rm -rf ~/.lvm
```

If you added `eval "$(lvm env)"` and `eval "$(lvm hook)"` to your shell config, remove those lines as well.


It is recommended to add the following to your shell configuration:

```bash
# ~/.bashrc or ~/.zshrc
eval "$(lvm env)"
eval "$(lvm hook)"
```

```fish
# ~/.config/fish/config.fish
lvm hook --shell fish | source
```

`lvm env` sets up `LVM_HOME`, adds each language's `current` binary directory to PATH, and outputs language-specific environment variables (e.g. `GOPATH`, `JAVA_HOME`, `FLUTTER_HOME`) — only for languages that have an active global version. It also snapshots the original environment so project overrides can be undone. `lvm hook` enables automatic **project-level** switching when entering a directory (when the directory contains `.lvmrc` or `.nvmrc` files). Project switching only changes the current shell's environment; it never modifies the global `current` symlink, so different terminals can use different versions at the same time.

`lvm hook` initialises the global PATH and environment variables itself, so `lvm env` is optional (it is still useful for `LVM_HOME` and for shells where the hook is not loaded).

## Quick Start

### Node.js

```bash
# List installable versions
lvm list-remote node          # All versions
lvm list-remote node --lts    # LTS versions only

# Install a specific version
lvm install node 22           # Install the latest 22.x.x
lvm install node 20.0.0       # Install an exact version
lvm install node --lts        # Install the latest LTS
lvm install node --lts=iron   # Install a specific LTS codename

# List installed versions
lvm list node

# Switch version
lvm use node 22
lvm use node                  # Without version: .lvmrc → .nvmrc → default alias → latest

# Switch and write .lvmrc (project-level lock)
lvm use node 22 --save

# Show current version
lvm current node
lvm current                   # Show current versions for all languages
```

### Go

```bash
# List installable versions
lvm list-remote go

# Install a specific version
lvm install go 1.22
lvm install go 1.21.0

# List installed versions
lvm list go

# Switch version
lvm use go 1.22.0

# Show current version
lvm current go
```

### Java

```bash
# List installable versions
lvm list-remote java

# Install a specific version
lvm install java 21           # Install the latest 21.x.x
lvm install java 8            # Legacy LTS

# List installed versions
lvm list java

# Switch version
lvm use java 21

# Show current version
lvm current java
```

### Python

```bash
# List installable versions
lvm list-remote python

# Install a specific version
lvm install python 3.12       # Install the latest 3.12.x
lvm install python 3.11.15     # Exact version

# List installed versions
lvm list python

# Switch version
lvm use python 3.12

# Show current version
lvm current python
```

### Dart

```bash
# List installable versions
lvm list-remote dart

# Install a specific version
lvm install dart 3.6
lvm install dart 3.5.0

# List installed versions
lvm list dart

# Switch version
lvm use dart 3.6

# Show current version
lvm current dart
```

### Flutter

```bash
# List installable versions
lvm list-remote flutter

# Install a specific version
lvm install flutter 3.29
lvm install flutter 3.27.0

# List installed versions
lvm list flutter

# Switch version
lvm use flutter 3.29

# Show current version
lvm current flutter
```

### Kotlin

```bash
# List installable versions
lvm list-remote kotlin

# Install a specific version
lvm install kotlin 2.0
lvm install kotlin 1.9.22

# List installed versions
lvm list kotlin

# Switch version
lvm use kotlin 2.0

# Show current version
lvm current kotlin
```

### Rust

```bash
# List installable versions
lvm list-remote rust

# Install a specific version
lvm install rust 1.96
lvm install rust 1.88.0

# List installed versions
lvm list rust

# Switch version
lvm use rust 1.88.0

# Show current version
lvm current rust
```

## Commands

| Command | Description |
| --------- | ------------- |
| `lvm install [language] [version]` | Install a version. Without arguments, installs all from `.lvmrc`; falls back to per-language RC files (`.nvmrc` for Node) if no `.lvmrc`. Supports `--lts`, `--save`, `--no-default`, `--offline`, `--reinstall-packages-from` |
| `lvm uninstall <language> <version>` | Uninstall a version |
| `lvm use [language] [version]` | Switch the **global** version. Without version, resolves via `.lvmrc` → RC file (`.nvmrc` for Node) → default alias → latest. Supports `--save`, `--no-default`. Use `--shell <bash\|zsh\|fish\|powershell>` to print shell activation code instead of changing global symlinks, and `--reset --shell <shell>` to clear project overrides |
| `lvm list <language>` | List installed versions (marks current/default) |
| `lvm list-remote <language>` | List installable versions. Supports `--lts` to filter LTS only |
| `lvm current [language]` | Show the active version. Without language, shows all languages |
| `lvm alias <language>` | List all aliases for a language |
| `lvm alias <language> <name>` | Show the version for a specific alias |
| `lvm alias <language> <name> <version>` | Set an alias (version supports exact or partial semver, `system`, and `lts/*` names) |
| `lvm unalias <language> <name>` | Delete an alias |
| `lvm which <language> [version]` | Show the binary path for a version (defaults to current) |
| `lvm env` | Output shell environment variable setup script (LVM_HOME, GOPATH, KOTLIN_HOME, FLUTTER_HOME, PUB_CACHE, PATH) |
| `lvm env --shell <bash\|zsh\|fish>` | Output shell completion script |
| `lvm hook [--shell bash\|zsh\|fish\|powershell]` | Output shell auto-switch hook (bash: `PROMPT_COMMAND`, zsh: `chpwd`, fish: `--on-variable PWD`, powershell: `prompt`) |
| `lvm prune <language> [--keep N]` | Remove all but N newest versions (skips current/default). Default keep=3 |
| `lvm cache dir` | Show the download and cache directories |
| `lvm cache clear` | Clear the download cache |
| `lvm debug` | Show debug info (LVM_HOME, PATH, registered languages, current versions, etc.) |

### Version Resolution

`lvm use` and `lvm install` support multiple ways to specify a version:

| Syntax | Example | Description |
| ------ | ------- | ----------- |
| Full semver | `20.14.0`, `1.22.0` | Exact version |
| Partial version | `22`, `20.18`, `1.22` | Auto-resolves to the latest matching version |
| Latest LTS | `--lts` | Install or use the latest LTS version |
| LTS codename | `--lts=iron` | Specify an LTS codename (e.g., iron, jod) |
| LTS syntax | `lts/*`, `lts/iron`, `lts/-1` | Pass as version argument (`-1` = second-latest LTS line) |
| system | `system` | Use the system-installed version (remove lvm symlink) |

## Configuration

### Project-level version lock

Create a `.lvmrc` file in your project root with the format `language=version`:

```ini
node=22.0.0
go=1.22.3
```

Supports `#` comments and blank lines. Multiple languages can be specified in the same file.

**`.nvmrc` compatibility**: lvm also reads `.nvmrc` files. `.lvmrc` takes priority over `.nvmrc` — if both exist, `.lvmrc` is used. This ensures seamless migration from nvm/fnm — just keep your existing `.nvmrc` files.

Run `lvm install` without arguments to install all versions declared in `.lvmrc` at once. Entries pinned to `system` are skipped.

lvm automatically switches all declared versions when entering the directory (requires `eval "$(lvm hook)"` in your shell config; fish: `lvm hook --shell fish | source`). `.nvmrc`-only projects are also supported for automatic switching. Values may be exact or partial versions and alias names (`default` or a user-defined alias).

#### `.nvmrc` file format

`.nvmrc` is read for Node.js when no `.lvmrc` exists. Supported syntax:

|  Syntax | Example `.nvmrc` | Resolves To |
|  ------ | ----------------- | ----------- |
|  Exact version | `20.14.0` | That version |
|  Partial version | `22` | Latest 22.x.x |
|  LTS | `lts/*` or `--lts` | Latest LTS |
|  LTS codename | `lts/iron` | Specific LTS line |
|  Latest LTS offset | `lts/-1` | Second-latest LTS major |
|  Latest stable | `node` | Latest non-LTS release |

If `.lvmrc` and `.nvmrc` both exist, `.lvmrc` takes priority — `.nvmrc` is only used as a fallback.

#### Global vs project-level versions

- `lvm use node 26` (without `--shell`) performs a **global** switch: it updates the `current` symlink and the `default` alias. New shells and tools that do not run the hook use this version.
- Project auto-switching (`.lvmrc`/`.nvmrc` + `lvm hook`) is **shell-local**. It exports `LVM_<LANG>_VERSION` (for example `LVM_NODE_VERSION`), the language's home variables (`JAVA_HOME`, `GOPATH`, `FLUTTER_HOME`, ...), and prepends that version's `bin` directory to `PATH`. It does **not** modify global symlinks, so two terminals can use two different versions at the same time.
- `lvm current`, `lvm which`, and `lvm list` prefer the current shell's `LVM_<LANG>_VERSION` over the global symlink.
- `lvm use --shell <shell>` prints the activation script (used internally by the hook). `lvm use --reset --shell <shell>` clears project overrides and falls back to the global versions.
- `lvm env` snapshots the original values of managed environment variables so `lvm use --reset` can restore them when leaving a project.
- Tools that do not run the shell hook (IDEs launched outside a terminal, GUI apps, cron) do not receive project overrides and use the global version. Launch them from a shell where the hook has run, or set `LVM_<LANG>_VERSION` in their environment.

Use `--save` / `-w` to automatically write `.lvmrc` after install or switch:

```bash
lvm install node 22 --save
lvm use go 1.22 --save
```

### Aliases — Custom version names

```bash
lvm alias node default 22        # Set the default version
lvm alias go stable 1.22.0       # Set an alias
lvm alias node                   # List all aliases
lvm alias node default           # View the default alias
lvm unalias node stable          # Delete an alias
```

### `--reinstall-packages-from` — Migrate global packages (Node.js only)

When upgrading Node.js versions, reinstall all global packages from a previous version:

```bash
lvm install node 22 --reinstall-packages-from=20.14.0
```

This lists global packages from the old version and installs them on the new one (skips `npm`, `corepack`).

### `default-packages` — Auto-installed global packages (Node.js only)

Write one package per line in `~/.lvm/default-packages` (supports `#` comments). Use `package@version` to pin a specific version for compatibility:

```text
# Auto-installed after each Node.js installation
pnpm@8.15.9
typescript
eslint
```

## Features

- **Multi-language**: Node.js, Go, Java, Python, Dart, Flutter, Kotlin, and Rust — plugin-based architecture for easy extension
- **Mirror acceleration**: Each language supports a configurable mirror source via `LVM_*_MIRROR` environment variables
- **Architecture fallback**: Automatically falls back from `arm64` to `x64` when native builds are unavailable (Java 8 on Apple Silicon, older Node/Go versions, etc.)
- **Security verification**: Automatically verifies SHA256 checksums after download
- **Zero system pollution**: Versions are isolated in `~/.lvm`, no system directories are modified
- **Per-version isolation**: Packages for each version are fully isolated. `go install` goes to `$GOPATH/bin` (points to current version), `npm install -g` installs to the version directory — no sharing between versions
- **Symlink switching**: Lossless, atomic version switching
- **Offline mode**: `--offline` uses cache only
- **Shell auto-switch**: `lvm hook` outputs hook scripts for bash/zsh/fish/powershell that auto-switch versions when entering directories with `.lvmrc` or `.nvmrc`

### Mirror Configuration

Each language supports a custom mirror via environment variables:

```bash
# Node.js
export LVM_NODE_MIRROR=https://mirrors.ustc.edu.cn/node/

# Go (supports go.dev and golang.google.cn)
export LVM_GO_MIRROR=https://golang.google.cn/dl  # domestic mirror
# export LVM_GO_MIRROR=https://go.dev/dl          # international mirror (default)

# Java (Adoptium API, defaults to https://api.adoptium.net/v3)
export LVM_JAVA_MIRROR=https://api.adoptium.net/v3

# Python (python-build-standalone, defaults to https://github.com/astral-sh/python-build-standalone)
export LVM_PYTHON_MIRROR=https://github.com/astral-sh/python-build-standalone

# Dart (defaults to https://storage.googleapis.com/dart-archive)
export LVM_DART_MIRROR=https://storage.googleapis.com/dart-archive

# Flutter (defaults to https://storage.googleapis.com/flutter_infra_release/releases)
export LVM_FLUTTER_MIRROR=https://storage.googleapis.com/flutter_infra_release/releases

# Kotlin (defaults to https://github.com/JetBrains/kotlin/releases/download)
export LVM_KOTLIN_MIRROR=https://github.com/JetBrains/kotlin/releases/download

# Rust (defaults to https://static.rust-lang.org/dist)
export LVM_RUST_MIRROR=https://static.rust-lang.org/dist
```

## Environment Variables

| Variable | Default | Description |
| -------- | ------- | ----------- |
| `LVM_NODE_MIRROR` | `https://nodejs.org/dist` | Node.js download mirror |
| `LVM_GO_MIRROR` | `https://go.dev/dl` | Go download mirror |
| `LVM_JAVA_MIRROR` | `https://api.adoptium.net/v3` | Java (Eclipse Temurin) API base URL |
| `LVM_PYTHON_MIRROR` | `https://github.com/astral-sh/python-build-standalone/releases/download` | Python build-standalone download base |
| `LVM_PYTHON_TAG` | `20260623` | Python build-standalone release tag |
| `LVM_DART_MIRROR` | `https://storage.googleapis.com/dart-archive` | Dart SDK download mirror |
| `LVM_FLUTTER_MIRROR` | `https://storage.googleapis.com/flutter_infra_release/releases` | Flutter SDK download mirror |
| `LVM_KOTLIN_MIRROR` | `https://github.com/JetBrains/kotlin/releases/download` | Kotlin compiler download mirror |
| `LVM_RUST_MIRROR` | `https://static.rust-lang.org/dist` | Rust toolchain download mirror |
| `XDG_DATA_HOME` | `~/.local/share` (fallback: `~/.lvm`) | Override LVM data directory (`$XDG_DATA_HOME/lvm`) |

Set any of these in your environment to use a custom mirror or cache directory. Example:

```bash
# Use a Node.js mirror in China
export LVM_NODE_MIRROR=https://npmmirror.com/mirrors/node

# Store LVM data in a custom location
export XDG_DATA_HOME=/data/lvm
```


## Shell Integration

Add the following to your shell configuration (`~/.bashrc` or `~/.zshrc`):

```bash
eval "$(lvm env)"    # PATH and language-specific env vars
eval "$(lvm hook)"   # .lvmrc / .nvmrc auto-switch hook
```

- **`lvm env`**: Outputs `LVM_HOME`, each language's `current` binary directory, and language-specific variables (`GOPATH`, `FLUTTER_HOME`, `KOTLIN_HOME`, ...) for globally active languages. Only languages that are installed or globally active are included — never-installed languages contribute nothing, and their variables are never touched. It also snapshots the user's original environment so project overrides can be restored, and is safe to re-evaluate (no duplicate PATH entries). Windows outputs cmd.exe syntax. Optional: `lvm hook` initialises the same state on its own.
- **`lvm hook`**: Outputs the auto-switch script. Defaults to detecting the current shell; use `--shell` to override. bash uses `PROMPT_COMMAND`, zsh uses the `chpwd` hook, fish uses `--on-variable PWD`, powershell overrides the `prompt` function. On entering a directory containing `.lvmrc` or `.nvmrc`, it evaluates `lvm use --shell ...`, which only changes the current shell's environment, and prints `lvm: node 15.14.0` (stderr) when the active set changes. On leaving the project it evaluates `lvm use --reset --shell ...` to restore the global versions. It never changes global symlinks. Uses the actual binary path via `current_exe()` — works regardless of where `lvm` is installed. Not available on Windows (unless `--shell powershell` is explicitly given).
- **`lvm use --shell <bash|zsh|fish|powershell>`**: Prints shell activation code for project-level versions (`LVM_<LANG>_VERSION`, `PATH`, and language home variables). `system` removes LVM from `PATH` for that language, and `PATH` entries are replaced (never duplicated) on each switch. Add `--reset` to clear overrides.
- **Shell state variables**: `LVM_<LANG>_VERSION` (project version), `LVM_ACTIVE_DIR` (project root detected by the hook), and `LVM_PATH_PREFIX` (injected PATH entries, used to restore the previous order).
- **`lvm env --shell bash|zsh|fish`**: Outputs command completion scripts.
- **Node.js**: npm global packages are installed to the corresponding version directory; not shared after switching versions.
- **Go**: `GOPATH` is automatically set to `$LVM_HOME/current/go/packages` (symlink dynamically points to the current version). Binaries installed via `go install` are isolated from the system and other versions.
- **Java/Python/Dart/Flutter/Kotlin/Rust**: `JAVA_HOME` / `PYTHON_HOME` / `DART_HOME` / `FLUTTER_HOME` / `KOTLIN_HOME` are automatically set to the active version directory when switching.
- **Dart/Flutter**: `PUB_CACHE` is automatically set to the active version's `pub-cache` directory, isolating globally activated pub packages per version to prevent cross-version incompatibility.

## Storage Layout

```bash
~/.lvm/
├── bin/                  # Global binary symlinks (run via current/ PATH entries)
│   ├── node     -> current/node/bin/node
│   ├── go       -> current/go/bin/go
│   ├── java     -> current/java/bin/java
│   ├── python   -> current/python/bin/python3
│   ├── dart     -> current/dart/bin/dart
│   ├── flutter  -> current/flutter/bin/flutter
│   ├── kotlin   -> current/kotlin/bin/kotlin
│   ├── rustc    -> current/rust/bin/rustc
│   └── cargo    -> current/rust/bin/cargo
├── current/
│   ├── node     -> ../node/v22.0.0   # Current active Node version
│   ├── go       -> ../go/v1.22.0     # Current active Go version
│   ├── java     -> ../java/jdk-21.0.3
│   ├── python   -> ../python/3.12.4
│   ├── dart     -> ../dart/3.6.0
│   │   └── pub-cache/                 # pub global packages (per-version)
│   ├── flutter  -> ../flutter/3.29.0
│   │   └── pub-cache/                 # pub global packages (per-version)
│   └── kotlin   -> ../kotlin/2.0.0
├── node/                 # Installed Node.js versions
│   ├── v20.18.0/         # npm install -g → lib/node_modules/ (per-version)
│   └── v22.0.0/
├── go/                   # Installed Go versions
│   ├── v1.21.0/
│   │   └── packages/bin/ # Binaries installed via go install (per-version)
│   └── v1.22.0/
│       └── packages/bin/
├── java/                 # Installed Java versions (Adoptium Temurin)
│   └── jdk-21.0.3/
├── python/               # Installed Python versions (python-build-standalone)
│   └── 3.12.4/
├── dart/                 # Installed Dart versions
│   └── 3.6.0/
│       └── pub-cache/    # pub global packages (per-version isolation)
├── flutter/              # Installed Flutter versions
│   └── 3.29.0/
│       └── pub-cache/    # pub global packages (per-version isolation)
├── kotlin/               # Installed Kotlin compiler versions
│   └── 2.0.0/
├── rust/                 # Installed Rust toolchain versions
│   └── 1.82.0/
│       ├── bin/          # rustc, cargo, rustdoc (symlinks into rustc/bin/, cargo/bin/)
│       ├── rustc/
│       │   └── bin/
│       ├── cargo/
│       │   └── bin/
│       └── ...
├── aliases/              # Alias configuration
│   ├── node/
│   │   └── default -> 22
│   └── go/
│       └── stable -> 1.22.0
├── cache/                # Version list cache
├── downloads/            # Download cache (installation archives)
└── default-packages      # Node.js auto-install list
```

On Windows, official Node.js zip archives unpack with `node.exe`, `npm.cmd` and `npx.cmd` at the root of the version directory instead of in `bin/`; lvm detects both layouts automatically.

## Comparison

| Feature | nvm | fnm | gvm | lvm |
| ------- | --- | --- | --- | --- |
| Language | Shell | Rust | Shell | Rust |
| Cross-platform | Unix only | ✓ | Unix only | ✓ |
| Performance | Slow | Fast | Slow | Fast |
| Multi-language | Node only | Node only | Go only | ✓ Plugin-based |
| Mirror acceleration | ✗ | ✗ | ✗ | ✓ Built-in |
| SHA256 checksum | ✗ | ✗ | ✗ | ✓ |
| Offline mode | ✗ | ✗ | ✗ | ✓ |
| Auto-switch | ✗ | ✗ | ✗ | ✓ Built-in hook |
| Project-level lock | .nvmrc | .node-version | ✗ | .lvmrc + .nvmrc |
