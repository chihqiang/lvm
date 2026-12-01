# lvm

Rust 实现的多运行时版本管理工具，跨平台单二进制，统一管理 **Node.js、Go、Java、Python、Dart、Flutter、Kotlin、Rust** 八种运行时版本，支持全局 / 项目自动切换，内置镜像加速，环境隔离无系统污染。

[![Check](https://github.com/chihqiang/lvm/actions/workflows/check.yml/badge.svg)](https://github.com/chihqiang/lvm/actions/workflows/check.yml)
[![HitCount](https://views.whatilearened.today/views/github/chihqiang/lvm.svg)](https://github.com/chihqiang/lvm)
[![lvm version](https://img.shields.io/github/v/release/chihqiang/lvm?color=yellow)](https://github.com/chihqiang/lvm/releases)
[![Rust](https://img.shields.io/badge/rust-stable-blue.svg)](https://www.rust-lang.org)
[![License](https://img.shields.io/github/license/chihqiang/lvm)](https://github.com/chihqiang/lvm)
[![Last commit](https://img.shields.io/github/last-commit/chihqiang/lvm)](https://github.com/chihqiang/lvm)

**语言**: [English](README.md)

## Installation

```bash
curl -fsSL https://raw.githubusercontent.com/chihqiang/lvm/main/install.sh | bash
```

脚本自动检测系统架构，下载对应二进制并安装到 `/usr/local/bin/lvm`。

或从 [Releases](https://github.com/chihqiang/lvm/releases) 手动下载对应平台的二进制，放入 PATH 即可。

## Uninstallation（卸载）

删除二进制文件和数据目录：

```bash
rm /usr/local/bin/lvm
rm -rf ~/.lvm
```

如果你曾在 shell 配置中添加过 `eval "$(lvm env)"` 和 `eval "$(lvm hook)"`，也要一并移除。


推荐在 shell 配置文件中添加：

```bash
# ~/.bashrc 或 ~/.zshrc
eval "$(lvm env)"
eval "$(lvm hook)"
```

```fish
# ~/.config/fish/config.fish
lvm hook --shell fish | source
```

`lvm env` 设置 `LVM_HOME`、将各语言的 `current` 二进制目录加入 PATH，并输出各语言的环境变量（如 `GOPATH`、`JAVA_HOME`、`FLUTTER_HOME`）——仅对存在全局激活版本的语言生效，同时记录原始环境值以便项目切换后恢复。`lvm hook` 启用进入目录时的**项目级**自动切换（当目录包含 `.lvmrc` 或 `.nvmrc` 时）。项目级切换只修改当前 shell 的环境变量，不会改动全局 `current` 软链接，因此不同终端可以同时使用不同版本。

`lvm hook` 自身也会初始化全局 PATH 与环境变量，因此 `lvm env` 是可选的（主要用于 `LVM_HOME` 以及无法加载 hook 的场景）。

## Quick Start

### Node.js

```bash
# 查看可安装版本
lvm list-remote node          # 所有版本
lvm list-remote node --lts    # 仅 LTS 版本

# 安装指定版本
lvm install node 22           # 安装最新的 22.x.x
lvm install node 20.0.0       # 安装精确版本
lvm install node --lts        # 安装最新 LTS
lvm install node --lts=iron   # 安装指定 LTS 代号

# 列出已安装版本
lvm list node

# 切换使用版本
lvm use node 22
lvm use node                  # 不指定版本：.lvmrc → .nvmrc → 默认别名 → 最新版

# 切换后同时写入 .lvmrc（项目级锁定）
lvm use node 22 --save

# 查看当前版本
lvm current node
lvm current                   # 查看所有语言当前版本
```

### Go

```bash
# 查看可安装版本
lvm list-remote go

# 安装指定版本
lvm install go 1.22
lvm install go 1.21.0

# 列出已安装版本
lvm list go

# 切换使用版本
lvm use go 1.22.0

# 查看当前版本
lvm current go
```

### Java

```bash
# 查看可安装版本
lvm list-remote java

# 安装指定版本
lvm install java 21           # 安装最新的 21.x.x
lvm install java 8            # 旧版 LTS

# 列出已安装版本
lvm list java

# 切换使用版本
lvm use java 21

# 查看当前版本
lvm current java
```

### Python

```bash
# 查看可安装版本
lvm list-remote python

# 安装指定版本
lvm install python 3.12       # 安装最新的 3.12.x
lvm install python 3.11.15       # 精确版本

# 列出已安装版本
lvm list python

# 切换使用版本
lvm use python 3.12

# 查看当前版本
lvm current python
```

### Dart

```bash
# 查看可安装版本
lvm list-remote dart

# 安装指定版本
lvm install dart 3.6
lvm install dart 3.5.0

# 列出已安装版本
lvm list dart

# 切换使用版本
lvm use dart 3.6

# 查看当前版本
lvm current dart
```

### Flutter

```bash
# 查看可安装版本
lvm list-remote flutter

# 安装指定版本
lvm install flutter 3.29
lvm install flutter 3.27.0

# 列出已安装版本
lvm list flutter

# 切换使用版本
lvm use flutter 3.29

# 查看当前版本
lvm current flutter
```

### Kotlin

```bash
# 查看可安装版本
lvm list-remote kotlin

# 安装指定版本
lvm install kotlin 2.0
lvm install kotlin 1.9.22

# 列出已安装版本
lvm list kotlin

# 切换使用版本
lvm use kotlin 2.0

# 查看当前版本
lvm current kotlin
```

### Rust

```bash
# 查看可安装版本
lvm list-remote rust

# 安装指定版本
lvm install rust 1.96
lvm install rust 1.88.0

# 列出已安装版本
lvm list rust

# 切换使用版本
lvm use rust 1.88.0

# 查看当前版本
lvm current rust
```

## Commands

| Command | Description |
| ------- | ----------- |
| `lvm install [language] [version]` | 安装指定版本。省略参数则安装 `.lvmrc` 中所有语言，无 `.lvmrc` 时回退到各语言的 RC 文件（Node 为 `.nvmrc`）。支持 `--lts`、`--save`、`--no-default`、`--offline`、`--reinstall-packages-from` |
| `lvm uninstall <language> <version>` | 卸载已安装版本 |
| `lvm use [language] [version]` | 切换**全局**版本，不指定 version 时按 `.lvmrc` → RC 文件（Node 为 `.nvmrc`）→ 默认别名 → 最新版查找。支持 `--save`、`--no-default`。使用 `--shell <bash\|zsh\|fish\|powershell>` 只输出 shell 激活代码而不改全局软链接，`--reset --shell <shell>` 清理项目级覆盖 |
| `lvm list <language>` | 列出已安装版本（标记 current/default） |
| `lvm list-remote <language>` | 列出可安装版本，支持 `--lts` 过滤仅 LTS |
| `lvm current [language]` | 显示当前使用版本，不指定 language 显示所有语言 |
| `lvm alias <language>` | 列出该语言所有别名 |
| `lvm alias <language> <name>` | 查看指定别名对应的版本 |
| `lvm alias <language> <name> <version>` | 设置别名（version 支持 semver、`system`、`lts/*`、semver 范围） |
| `lvm unalias <language> <name>` | 删除别名 |
| `lvm which <language> [version]` | 显示指定版本二进制路径（默认当前） |
| `lvm env` | 输出 shell 环境变量设置脚本（LVM_HOME、GOPATH、KOTLIN_HOME、FLUTTER_HOME、PUB_CACHE、PATH） |
| `lvm env --shell <bash\|zsh\|fish>` | 输出对应 shell 的补全脚本 |
| `lvm hook [--shell bash\|zsh\|fish\|powershell]` | 输出 shell 自动切换 hook（bash: `PROMPT_COMMAND`，zsh: `chpwd`，fish: `--on-variable PWD`，powershell: `prompt`） |
| `lvm prune <language> [--keep N]` | 删除旧版本，保留最新的 N 个（跳过 current/default）。默认 keep=3 |
| `lvm cache dir` | 显示下载缓存和版本列表缓存目录 |
| `lvm cache clear` | 清空下载缓存 |
| `lvm debug` | 显示调试信息（LVM_HOME、PATH、已注册语言、当前版本等） |

### Version Resolution

`lvm use` 和 `lvm install` 支持多种版本指定方式：

| 语法 | 示例 | 说明 |
| ---- | ---- | ---- |
| 完整 semver | `20.14.0`、`1.22.0` | 精确版本号 |
| 部分版本 | `22`、`20.18`、`1.22` | 自动匹配最新匹配版本 |
| LTS 最新 | `--lts` | 安装或使用最新 LTS 版本 |
| LTS 代号 | `--lts=iron` | 指定 LTS 代号（如 iron、jod） |
| LTS 语法 | `lts/*`、`lts/iron`、`lts/-1` | 作为 version 参数传入（`-1` = 次新 LTS line） |
| system | `system` | 使用系统已安装的版本（移除 lvm 符号链接） |

## Configuration

### `.lvmrc` / `.nvmrc` — 项目级版本锁定

在项目根目录创建 `.lvmrc`，按 `language=version` 格式写入：

```ini
node=22.0.0
go=1.22.3
```

支持 `#` 注释和空行。多语言可写在同一文件中。

**`.nvmrc` 兼容**：lvm 也会读取 `.nvmrc` 文件。`.lvmrc` 优先级高于 `.nvmrc`——两者同时存在时优先使用 `.lvmrc`。这意味着从 nvm/fnm 迁移无需额外配置——保留你的 `.nvmrc` 即可。

执行 `lvm install`（不传参数）会一次安装 `.lvmrc` 中声明的所有版本，`system` 条目会被跳过。

lvm 进入该目录时（需在 shell 配置中 `eval "$(lvm hook)"`；fish 用 `lvm hook --shell fish | source`）自动切换所有声明的版本。仅含 `.nvmrc` 的项目也同样支持自动切换。值可以是精确/部分版本，也可以是别名（`default` 或自定义别名）。

#### `.nvmrc` 文件格式

当不存在 `.lvmrc` 时，lvm 会读取 `.nvmrc`（仅对 Node.js 生效）。支持以下语法：

| 语法 | 示例 `.nvmrc` | 解析结果 |
|------|---------------|---------|
| 精确版本 | `20.14.0` | 该版本 |
| 部分版本 | `22` | 最新的 22.x.x |
| LTS | `lts/*` 或 `--lts` | 最新的 LTS 版本 |
| LTS 代号 | `lts/iron` | 指定的 LTS 大版本 |
| LTS 偏移 | `lts/-1` | 倒数第二个 LTS 大版本 |
| 最新稳定版 | `node` | 最新的非 LTS 发布版 |

若 `.lvmrc` 与 `.nvmrc` 同时存在， `.lvmrc` 优先—— `.nvmrc` 仅作为回退。

#### 全局版本与项目级版本

- `lvm use node 26`（不带 `--shell`）是**全局**切换：更新 `current` 软链接和 `default` 别名。新开的 shell、未运行 hook 的工具都使用该版本。
- 项目自动切换（`.lvmrc`/`.nvmrc` + `lvm hook`）只在**当前 shell 内生效**：导出 `LVM_<LANG>_VERSION`（例如 `LVM_NODE_VERSION`）、语言对应的 HOME/GOPATH/PUB_CACHE 变量，并把该版本的 `bin` 目录前置到 `PATH`。它**不会**修改全局软链接，因此两个终端可以同时使用不同版本。
- `lvm current`、`lvm which`、`lvm list` 会优先读取当前 shell 的 `LVM_<LANG>_VERSION`，其次才是全局软链接。
- `lvm use --shell <shell>` 输出激活脚本（hook 内部使用）；`lvm use --reset --shell <shell>` 清理项目级覆盖并回退到全局版本。
- `lvm env` 会记录被管理环境变量的原始值，便于离开项目时恢复。
- 不经过 shell hook 的工具（从桌面图标启动的 IDE、GUI 程序、cron）不会获得项目级覆盖，而是使用全局版本。请从已运行 hook 的 shell 中启动它们，或在其环境变量中手动设置 `LVM_<LANG>_VERSION`。

使用 `--save` / `-w` 可在安装或切换后自动写入：

```bash
lvm install node 22 --save
lvm use go 1.22 --save
```

### Aliases — 自定义版本名

```bash
lvm alias node default 22        # 设置默认版本
lvm alias go stable 1.22.0       # 设置别名
lvm alias node                   # 列出所有别名
lvm alias node default           # 查看 default 别名
lvm unalias node stable          # 删除别名
```

### `--reinstall-packages-from` — 迁移全局包（仅 Node.js）

升级 Node.js 版本时，从旧版本迁移所有全局包：

```bash
lvm install node 22 --reinstall-packages-from=20.14.0
```

该命令列出旧版本的全局包，在新版本上重新安装（跳过 `npm`、`corepack`）。

### `default-packages` — 安装后自动安装的全局包（仅 Node.js）

在 `~/.lvm/default-packages` 中每行写一个包名（支持 `#` 注释）。使用 `package@version` 可以锁定版本以确保兼容性：

```text
# 每次安装 Node.js 后自动安装
pnpm@8.15.9
typescript
eslint
```

## Features

- **多语言**：Node.js、Go、Java、Python、Dart、Flutter、Kotlin、Rust，插件式架构易于扩展
- **镜像加速**：每种语言均支持通过 `LVM_*_MIRROR` 环境变量配置镜像源
- **架构回退**：当原生架构无可用构建时（如 Apple Silicon 上 Java 8、旧版 Node/Go 等），自动从 `arm64` 回退到 `x64`
- **安全校验**：下载后自动验证 SHA256 校验和
- **零系统污染**：版本隔离在 `~/.lvm`，不修改系统目录
- **Per-version 隔离**：每个版本的包完全隔离。`go install` 安装到 `$GOPATH/bin`（指向当前版本），`npm install -g` 安装到版本目录，切换版本后不共享
- **符号链接切换**：无损、原子化的版本切换
- **离线模式**：`--offline` 仅使用缓存
- **Shell 自动切换**：`lvm hook` 输出 bash/zsh/fish/powershell hook 脚本，进入含 `.lvmrc` 或 `.nvmrc` 的目录时自动切换版本

### 镜像源配置

每种语言均支持通过环境变量自定义镜像源：

```bash
# Node.js
export LVM_NODE_MIRROR=https://mirrors.ustc.edu.cn/node/

# Go（支持 go.dev 和 golang.google.cn）
export LVM_GO_MIRROR=https://golang.google.cn/dl  # 国内镜像
# export LVM_GO_MIRROR=https://go.dev/dl          # 国际镜像（默认）

# Java（Adoptium API，默认 https://api.adoptium.net/v3）
export LVM_JAVA_MIRROR=https://api.adoptium.net/v3

# Python（python-build-standalone，默认 https://github.com/astral-sh/python-build-standalone）
export LVM_PYTHON_MIRROR=https://github.com/astral-sh/python-build-standalone

# Dart（默认 https://storage.googleapis.com/dart-archive）
export LVM_DART_MIRROR=https://storage.googleapis.com/dart-archive

# Flutter（默认 https://storage.googleapis.com/flutter_infra_release/releases）
export LVM_FLUTTER_MIRROR=https://storage.googleapis.com/flutter_infra_release/releases

# Kotlin（默认 https://github.com/JetBrains/kotlin/releases/download）
export LVM_KOTLIN_MIRROR=https://github.com/JetBrains/kotlin/releases/download

# Rust（默认 https://static.rust-lang.org/dist）
export LVM_RUST_MIRROR=https://static.rust-lang.org/dist
```

## 环境变量

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `LVM_NODE_MIRROR` | `https://nodejs.org/dist` | Node.js 下载镜像 |
| `LVM_GO_MIRROR` | `https://go.dev/dl` | Go 下载镜像 |
| `LVM_JAVA_MIRROR` | `https://api.adoptium.net/v3` | Java（Eclipse Temurin）API 地址 |
| `LVM_PYTHON_MIRROR` | `https://github.com/astral-sh/python-build-standalone/releases/download` | Python build-standalone 下载地址 |
| `LVM_PYTHON_TAG` | `20260623` | Python build-standalone 发布标签 |
| `LVM_DART_MIRROR` | `https://storage.googleapis.com/dart-archive` | Dart SDK 下载镜像 |
| `LVM_FLUTTER_MIRROR` | `https://storage.googleapis.com/flutter_infra_release/releases` | Flutter SDK 下载镜像 |
| `LVM_KOTLIN_MIRROR` | `https://github.com/JetBrains/kotlin/releases/download` | Kotlin 编译器下载镜像 |
| `LVM_RUST_MIRROR` | `https://static.rust-lang.org/dist` | Rust 工具链下载镜像 |
| `XDG_DATA_HOME` | `~/.local/share`（回退：`~/.lvm`） | 自定义 LVM 数据目录（`$XDG_DATA_HOME/lvm`） |

设置以上任意环境变量即可使用自定义镜像或缓存目录。示例：

```bash
# 使用国内 Node.js 镜像
export LVM_NODE_MIRROR=https://npmmirror.com/mirrors/node

# 将 LVM 数据存放到自定义位置
export XDG_DATA_HOME=/data/lvm
```


## Shell Integration

将以下内容加入你的 shell 配置（`~/.bashrc` 或 `~/.zshrc`）：

```bash
eval "$(lvm env)"    # PATH 和各语言环境变量
eval "$(lvm hook)"   # .lvmrc / .nvmrc 自动切换 hook
```

- **`lvm env`**：输出 `LVM_HOME`、各语言的 `current` 二进制目录，以及全局激活语言的 `GOPATH`、`FLUTTER_HOME`、`KOTLIN_HOME` 等环境变量。仅包含已安装或已全局激活的语言——从未安装过的语言不会出现在输出中，其变量也不会被改动。该命令同时记录用户原始环境值以便项目切换后恢复，重复执行不会产生重复 PATH 条目。Windows 输出 cmd.exe 语法。该命令是可选的，`lvm hook` 会自行初始化同样的状态。
- **`lvm hook`**：输出自动切换脚本。默认自动检测当前 shell，可用 `--shell` 指定。bash 通过 `PROMPT_COMMAND`，zsh 通过 `chpwd` 钩子，fish 使用 `--on-variable PWD`，powershell 覆写 `prompt` 函数。进入含 `.lvmrc` 或 `.nvmrc` 的目录时执行 `lvm use --shell ...`，只修改当前 shell 环境，并在生效版本变化时向 stderr 输出 `lvm: node 15.14.0` 提示；离开项目时执行 `lvm use --reset --shell ...` 恢复全局版本。全程不改动全局软链接。使用 `current_exe()` 获取实际的二进制路径，无论 lvm 安装在哪里都能正确工作。Windows 上不可用（除非显式 `--shell powershell`）。
- **`lvm use --shell <bash|zsh|fish|powershell>`**：输出项目级版本的激活代码（`LVM_<LANG>_VERSION`、`PATH` 及语言 HOME 变量）。`system` 会把该语言从 PATH 中移除，切换时会替换而非重复 PATH 条目。加 `--reset` 可清理覆盖。
- **Shell 状态变量**：`LVM_<LANG>_VERSION`（项目版本）、`LVM_ACTIVE_DIR`（hook 检测到的项目根目录）、`LVM_PATH_PREFIX`（注入的 PATH 条目，用于恢复原顺序）。
- **`lvm env --shell bash|zsh|fish`**：输出命令补全脚本。
- **Node.js**：npm 全局包安装到对应版本目录，切换版本后不共享。
- **Go**：`GOPATH` 自动设为 `$LVM_HOME/current/go/packages`（符号链接动态指向当前版本），`go install` 安装的二进制与系统和其他版本隔离。
- **Java/Python/Dart/Flutter/Kotlin/Rust**：切换版本时自动设置 `JAVA_HOME` / `PYTHON_HOME` / `DART_HOME` / `FLUTTER_HOME` / `KOTLIN_HOME`。
- **Dart/Flutter**：`PUB_CACHE` 自动设为当前版本的 `pub-cache` 目录，隔离不同版本的全局 pub 包，避免跨版本不兼容。

## Storage Layout

```bash
~/.lvm/
├── bin/                  # 全局二进制符号链接（通过 current/ 的 PATH 条目生效）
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
│   ├── node     -> ../node/v22.0.0   # 当前活动 Node 版本
│   ├── go       -> ../go/v1.22.0     # 当前活动 Go 版本
│   ├── java     -> ../java/jdk-21.0.3
│   ├── python   -> ../python/3.12.4
│   ├── dart     -> ../dart/3.6.0
│   │   └── pub-cache/                 # pub 全局包（per-version）
│   ├── flutter  -> ../flutter/3.29.0
│   │   └── pub-cache/                 # pub 全局包（per-version）
│   ├── kotlin   -> ../kotlin/2.0.0
│   └── rust     -> ../rust/1.82.0
├── node/                 # 已安装的 Node.js 版本
│   ├── v20.18.0/         # npm install -g → lib/node_modules/（per-version）
│   └── v22.0.0/
├── go/                   # 已安装的 Go 版本
│   ├── v1.21.0/
│   │   └── packages/bin/ # go install 安装的二进制（per-version）
│   └── v1.22.0/
│       └── packages/bin/
├── java/                 # 已安装的 Java 版本（Adoptium Temurin）
│   └── jdk-21.0.3/
├── python/               # 已安装的 Python 版本（python-build-standalone）
│   └── 3.12.4/
├── dart/                 # 已安装的 Dart 版本
│   └── 3.6.0/
│       └── pub-cache/    # pub 全局包（per-version 隔离）
├── flutter/              # 已安装的 Flutter 版本
│   └── 3.29.0/
│       └── pub-cache/    # pub 全局包（per-version 隔离）
├── kotlin/               # 已安装的 Kotlin 编译器版本
│   └── 2.0.0/
├── rust/                 # 已安装的 Rust 工具链版本
│   └── 1.82.0/
│       ├── bin/          # rustc、cargo、rustdoc（指向 rustc/bin/、cargo/bin/ 的符号链接）
│       ├── rustc/
│       │   └── bin/
│       ├── cargo/
│       │   └── bin/
│       └── ...
├── aliases/              # 别名配置
│   ├── node/
│   │   └── default -> 22
│   └── go/
│       └── stable -> 1.22.0
├── cache/                # 版本列表缓存
├── downloads/            # 下载缓存（安装包归档文件）
└── default-packages      # Node.js 自动安装列表
```

在 Windows 上，官方 Node.js zip 包会把 `node.exe`、`npm.cmd`、`npx.cmd` 解压到版本目录根目录而非 `bin/` 子目录；lvm 会自动识别这两种布局。

## Comparison

| Feature | nvm | fnm | gvm | lvm |
| ------- | --- | --- | --- | --- |
| 语言 | Shell | Rust | Shell | Rust |
| 跨平台 | 仅 Unix | ✓ | 仅 Unix | ✓ |
| 性能 | 慢 | 快 | 慢 | 快 |
| 多语言 | 仅 Node | 仅 Node | 仅 Go | ✓ 插件化扩展 |
| 镜像加速 | ✗ | ✗ | ✗ | ✓ 内置 |
| SHA256 校验 | ✗ | ✗ | ✗ | ✓ |
| 离线模式 | ✗ | ✗ | ✗ | ✓ |
| 自动切换 | ✗ | ✗ | ✗ | ✓ 内置 hook |
| 项目级锁定 | .nvmrc | .node-version | ✗ | .lvmrc + .nvmrc |
