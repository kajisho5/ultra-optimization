#!/bin/sh
# ultra を用意し、呼び方（コマンド名か、置いた場所）だけを標準出力に 1 行で出す。
#   sh install.sh
# 1. 同じバージョンがもうあれば、それを使う
# 2. GitHub のリリースから、この OS・CPU 用のファイルを落とし、SHA256SUMS と合うときだけ置く
# 3. だめなら、同じフォルダのソースから cargo で作る
# 置き場所は ~/.local/share/ultra-optimization/<バージョン>/。管理者の権限は使わず、PATH も変えない。
# ULTRA_RELEASES で、落とす所を替えられる（社内の写しなど。後ろに /v<バージョン>/<ファイル名> が付く）
set -eu

here=$(cd "$(dirname "$0")" && pwd)
version=$(sed -n 's/^  version: "\(.*\)"$/\1/p' "$here/SKILL.md")
from=${ULTRA_RELEASES:-https://github.com/kajisho5/ultra-optimization/releases/download}/v$version
say() { echo "ultra: $*" >&2; }
works() { [ "$("$1" --version 2> /dev/null)" = "ultra $version" ]; }

if works ultra; then
  echo ultra
  exit
fi

cpu=$(uname -m)
end=
case $(uname -s) in
  Linux) os=linux ;;
  Darwin) os=macos ;;
  MINGW* | MSYS* | CYGWIN*)
    os=windows end=.exe
    # ARM の Windows でも、Git の sh は x64 として動く
    case $(uname -s) in *ARM64*) cpu=arm64 ;; esac
    ;;
  *) os=other ;;
esac
case $cpu in
  x86_64 | amd64) cpu=x64 ;;
  aarch64 | arm64) cpu=arm64 ;;
esac
file=ultra-$os-$cpu$end
dir=${XDG_DATA_HOME:-$HOME/.local/share}/ultra-optimization/$version
ultra=$dir/ultra$end

if works "$ultra"; then
  echo "$ultra"
  exit
fi

mkdir -p "$dir"
work=$(mktemp -d "$dir/new.XXXXXX")
trap 'rm -rf "$work"' EXIT

get() {
  if command -v curl > /dev/null 2>&1; then
    curl -fsSL --connect-timeout 15 --max-time 180 -o "$2" "$1"
  elif command -v wget > /dev/null 2>&1; then
    wget -q -T 30 -O "$2" "$1"
  else
    say "neither curl nor wget is installed"
    return 1
  fi
}
hash() {
  if command -v sha256sum > /dev/null 2>&1; then sha256sum < "$1"; else shasum -a 256 < "$1"; fi | cut -d ' ' -f 1
}
download() {
  case $os-$cpu in
    linux-x64 | linux-arm64 | macos-x64 | macos-arm64 | windows-x64 | windows-arm64) ;;
    *) say "there is no ready-made build for $(uname -s) on $(uname -m)" && return 1 ;;
  esac
  get "$from/SHA256SUMS" "$work/sums" && get "$from/$file" "$work/ultra$end" || return 1
  want=$(awk -v file="$file" '$2 == file { print $1 }' "$work/sums")
  if [ -z "$want" ] || [ "$(hash "$work/ultra$end")" != "$want" ]; then
    say "$file does not match its SHA-256, so it is not used"
    return 1
  fi
  chmod +x "$work/ultra$end"
  works "$work/ultra$end" || { say "$file does not run here"; return 1; }
  # 最後に名前を変えて置く。同時に走っても、書きかけは見えない
  mv -f "$work/ultra$end" "$ultra"
}

if ! download; then
  if ! command -v cargo > /dev/null 2>&1; then
    say "could not download $from/$file, and cargo is not installed"
    exit 1
  fi
  say "building from source with cargo instead"
  cargo install --locked --path "$here/tool" --target-dir "$work/build" --root "$work" >&2
  mv -f "$work/bin/ultra$end" "$ultra"
fi
works "$ultra" || { say "$ultra does not answer with version $version"; exit 1; }
echo "$ultra"
