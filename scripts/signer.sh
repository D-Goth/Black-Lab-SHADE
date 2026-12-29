#!/usr/bin/env bash
set -euo pipefail
umask 077
exe=$1
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
publique=$(sed -n 's/^pub const KEY: &str = "\(.*\)";/\1/p' crates/shade-core/src/update.rs)
[ -n "${CLE:-}" ] || { echo "Clé de signature absente des secrets du dépôt."; exit 1; }
dir=$(mktemp -d)
trap 'rm -rf "$dir"' EXIT
case "$CLE" in
  untrusted*) printf '%s\n' "$CLE" > "$dir/cle" ;;
  *) printf '%s' "$CLE" | base64 -d > "$dir/cle" ;;
esac
printf '%s\n' "${PASSE:-}" | minisign -S -s "$dir/cle" -m "$exe" -x "$exe.minisig" -t "shade version:$version" > /dev/null
minisign -V -P "$publique" -m "$exe" -x "$exe.minisig"
