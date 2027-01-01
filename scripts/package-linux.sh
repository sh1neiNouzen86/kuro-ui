#!/usr/bin/env bash
set -euo pipefail

# Packages kuro-ui Linux SDK, demo binary, distro installers (.deb, .rpm, .pkg.tar.zst, .apk),
# .crate archives (kuro-ui, kuro-ffi), SHA256SUMS, and optional GPG detached signatures.
#
# Usage: scripts/package-linux.sh [--sign-gpg] [--arch x86_64|aarch64] [--require-all]

SIGN_GPG=0
REQUIRE_ALL=0
ARCH="$(uname -m)"
while [[ $# -gt 0 ]]; do
  case "$1" in
    --sign-gpg) SIGN_GPG=1; shift ;;
    --require-all) REQUIRE_ALL=1; shift ;;
    --arch) ARCH="${2:-}"; shift 2 ;;
    *) echo "Unknown flag: $1" >&2; exit 2 ;;
  esac
done

case "$ARCH" in
  x86_64|amd64) ARCH_LABEL="x86_64"; NFPM_ARCH="amd64" ;;
  aarch64|arm64) ARCH_LABEL="aarch64"; NFPM_ARCH="arm64" ;;
  *) echo "Unsupported arch: $ARCH" >&2; exit 2 ;;
esac

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
VERSION="$(cargo metadata --no-deps --format-version 1 --manifest-path "$REPO_ROOT/Cargo.toml" \
  | python3 -c 'import json,sys; m=json.load(sys.stdin); print(next(p["version"] for p in m["packages"] if p["name"]=="kuro-ui"))')"

BIN_PATH="$REPO_ROOT/target/release/kuro-demo"
LIB_PATH="$REPO_ROOT/target/release/libkuro_ui_ffi.so"
DIST_DIR="$REPO_ROOT/dist"
PKG_NAME="kuro-ui-sdk-${VERSION}-linux-${ARCH_LABEL}"

rm -rf "$DIST_DIR"
mkdir -p "$DIST_DIR"

# 1. Raw binary + C99 SDK tarball
cp "$BIN_PATH" "$DIST_DIR/kuro-demo-${VERSION}-linux-${ARCH_LABEL}"
chmod 755 "$DIST_DIR/kuro-demo-${VERSION}-linux-${ARCH_LABEL}"

STAGE="$DIST_DIR/${PKG_NAME}-stage"
mkdir -p "$STAGE/bin" "$STAGE/lib" "$STAGE/include"
cp "$BIN_PATH" "$STAGE/bin/kuro-demo"
cp "$LIB_PATH" "$STAGE/lib/libkuro_ui_ffi.so"
cp "$REPO_ROOT/crates/kuro-ffi/include/kuro_ui.h" "$STAGE/include/kuro_ui.h"
cp "$REPO_ROOT/LICENSE" "$STAGE/LICENSE"
tar -C "$DIST_DIR" -czf "$DIST_DIR/${PKG_NAME}.tar.gz" --transform "s|^${PKG_NAME}-stage|${PKG_NAME}|" "${PKG_NAME}-stage"
rm -rf "$STAGE"

# 2. Cargo .crate packages (kuro-ui & kuro-ffi)
(
  cd "$REPO_ROOT"
  cargo package -p kuro-ui --no-verify --allow-dirty
  cp "target/package/kuro-ui-${VERSION}.crate" "$DIST_DIR/"
  cargo package -p kuro-ffi --no-verify --allow-dirty || true
  if [[ -f "target/package/kuro-ffi-${VERSION}.crate" ]]; then
    cp "target/package/kuro-ffi-${VERSION}.crate" "$DIST_DIR/"
  fi
)

# 3. Distro installers via nfpm (.deb, .rpm, .pkg.tar.zst, .apk)
if command -v nfpm >/dev/null 2>&1; then
  export VERSION NFPM_ARCH BIN_PATH LIB_PATH REPO_ROOT
  for fmt in deb rpm archlinux apk; do
    case "$fmt" in
      deb)       ext="deb" ;;
      rpm)       ext="rpm" ;;
      archlinux) ext="pkg.tar.zst" ;;
      apk)       ext="apk" ;;
    esac
    nfpm package \
      --config "$REPO_ROOT/packaging/nfpm/nfpm.yaml" \
      --packager "$fmt" \
      --target "$DIST_DIR/${PKG_NAME}.${ext}"
    echo "[PACKAGED] ${PKG_NAME}.${ext}"
  done
else
  msg="nfpm not found — skipped .deb, .rpm, .pkg.tar.zst, .apk"
  if [[ "$REQUIRE_ALL" -eq 1 ]]; then
    echo "$msg" >&2
    exit 1
  fi
  echo "[WARN] $msg" >&2
fi

# 4. SHA-256 checksums
(
  cd "$DIST_DIR"
  sha256sum -- * > "SHA256SUMS-linux-${ARCH_LABEL}"
)

# 5. Optional GPG detached signatures
if [[ "$SIGN_GPG" -eq 1 ]]; then
  if ! command -v gpg >/dev/null 2>&1; then
    echo "gpg not found; cannot sign kuro-ui Linux artifacts" >&2
    exit 1
  fi
  GPG_ARGS=(--batch --yes --armor --detach-sign)
  [[ -n "${LINUX_GPG_KEY_ID:-}" ]] && GPG_ARGS+=(--local-user "$LINUX_GPG_KEY_ID")
  [[ -n "${LINUX_GPG_PASSPHRASE:-}" ]] && GPG_ARGS+=(--pinentry-mode loopback --passphrase "$LINUX_GPG_PASSPHRASE")
  for f in "$DIST_DIR"/*; do
    [[ -f "$f" && "$f" != *.asc ]] || continue
    gpg "${GPG_ARGS[@]}" "$f"
  done
  echo "[SIGNED] kuro-ui Linux GPG detached signatures created"
fi

echo "[DONE] kuro-ui Linux artifacts in $DIST_DIR:"
ls -lh "$DIST_DIR"
