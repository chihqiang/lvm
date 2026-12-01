#!/usr/bin/env bash
# 从源码编译并安装 lvm
#
# 用法:
#   scripts/install-local.sh               # 安装到 /usr/local/bin
#   scripts/install-local.sh ~/.local/bin  # 安装到指定目录
set -eu

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
DIR="${1:-${LVM_INSTALL_DIR:-/usr/local/bin}}"

cd "$ROOT"
cargo build --release

# 目标目录不可写时用 sudo
SUDO=""
if [ -d "$DIR" ] && [ ! -w "$DIR" ]; then
  SUDO="sudo"
fi

$SUDO mkdir -p "$DIR"
$SUDO cp "$ROOT/target/release/lvm" "$DIR/lvm"
$SUDO chmod 755 "$DIR/lvm"

echo "已安装: $("$DIR/lvm" --version) -> $DIR/lvm"
