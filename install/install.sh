#!/bin/sh
set -eu

REPO="${MANAGIT_REPO:-AMindFlow/managit}"
VERSION="${MANAGIT_VERSION:-latest}"
INSTALL_DIR="${MANAGIT_INSTALL_DIR:-$HOME/.local/bin}"

os="$(uname -s)"
arch="$(uname -m)"
case "$os-$arch" in
  Linux-x86_64) target="x86_64-unknown-linux-musl" ;;
  Linux-aarch64|Linux-arm64) target="aarch64-unknown-linux-musl" ;;
  Darwin-arm64) target="aarch64-apple-darwin" ;;
  Darwin-x86_64) target="x86_64-apple-darwin" ;;
  *)
    echo "Unsupported platform: $os-$arch" >&2
    exit 1
    ;;
esac

archive="managit-${target}.tar.gz"
if [ "$VERSION" = "latest" ]; then
  base_url="https://github.com/${REPO}/releases/latest/download"
else
  base_url="https://github.com/${REPO}/releases/download/${VERSION}"
fi

tmp_dir="$(mktemp -d)"
trap 'rm -rf "$tmp_dir"' EXIT

echo "Downloading ${archive} from ${base_url}..."
curl -fsSL "${base_url}/${archive}" -o "${tmp_dir}/${archive}"
curl -fsSL "${base_url}/SHA256SUMS" -o "${tmp_dir}/SHA256SUMS"

expected="$(awk -v f="$archive" '{ name=$2; sub(/^\*/, "", name); if (name == f) { print $1; exit } }' "${tmp_dir}/SHA256SUMS")"
if [ -z "$expected" ]; then
  echo "Checksum entry missing for ${archive} in SHA256SUMS" >&2
  exit 1
fi

if command -v sha256sum >/dev/null 2>&1; then
  actual="$(sha256sum "${tmp_dir}/${archive}" | awk '{ print $1 }')"
else
  actual="$(shasum -a 256 "${tmp_dir}/${archive}" | awk '{ print $1 }')"
fi

if [ "$expected" != "$actual" ]; then
  echo "SHA256 verification failed for ${archive}" >&2
  exit 1
fi

mkdir -p "$INSTALL_DIR"
tar -xzf "${tmp_dir}/${archive}" -C "$tmp_dir"
install -m 0755 "${tmp_dir}/managit" "${INSTALL_DIR}/managit"

# Create optional `mana` symlink only if absent or already pointing to managit.
mana_link="${INSTALL_DIR}/mana"
target_bin="${INSTALL_DIR}/managit"
if [ ! -e "$mana_link" ] && [ ! -L "$mana_link" ]; then
  ln -s "$target_bin" "$mana_link"
  echo "Installed managit and alias mana -> ${target_bin}"
elif [ -L "$mana_link" ]; then
  existing_target="$(readlink "$mana_link" || true)"
  if [ "$existing_target" = "$target_bin" ] || [ "$existing_target" = "managit" ]; then
    ln -sf "$target_bin" "$mana_link"
    echo "Updated managit and alias mana -> ${target_bin}"
  else
    echo "Installed managit -> ${target_bin} (skipped alias 'mana': symlink already points to ${existing_target})"
  fi
else
  echo "Installed managit -> ${target_bin} (skipped alias 'mana': ${mana_link} already exists)"
fi

case ":${PATH}:" in
  *":${INSTALL_DIR}:"*) ;;
  *) echo "Add ${INSTALL_DIR} to PATH to run 'managit' / 'mana' directly." ;;
esac
