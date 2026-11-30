#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 3 ]]; then
	printf 'Usage: %s TARGET [native|cross] [BINARY_DIRECTORY]\n' "$0" >&2
	exit 64
fi

build_target=$1
mode=${2:-native}
binary_dir=${3:-target/$build_target/release}
case "$mode" in
	native|cross) ;;
	*) printf 'Unknown verification mode: %s\n' "$mode" >&2; exit 64 ;;
esac

source_commit=$(git rev-parse HEAD)
source_revision=$(git rev-parse --short HEAD)
printf '[verify] Starting %s verification for %s at %s\n' "$mode" "$build_target" "$source_revision"
mkdir -p "$PWD/tmp"
manifest=$(mktemp "$PWD/tmp/release-build-info.XXXXXX")
trap 'rm -- "$manifest"' EXIT
printf 'source_commit=%s\ntarget=%s\nverification=%s\n' "$source_commit" "$build_target" "$mode" > "$manifest"

for binary in yazi ya; do
	path="$binary_dir/$binary"
	test -x "$path"
	if [[ "$mode" == native ]]; then
		version=$("$path" --version)
		printf '[verify] %s\n' "$version"
		if [[ ! "$version" =~ \(([0-9a-f]{7,40})\  ]] || [[ "$source_commit" != "${BASH_REMATCH[1]}"* ]]; then
			printf '[verify] Binary revision does not match source\n' >&2
			exit 1
		fi
	else
		strings -a "$path" | grep -F "$source_revision" > /dev/null
		printf '[verify] Embedded source revision found in %s\n' "$binary"
	fi
	checksum=$(openssl dgst -sha256 "$path" | awk '{print $NF}')
	printf '%s.sha256=%s\n' "$binary" "$checksum" >> "$manifest"
done

mv "$manifest" "$binary_dir/BUILD-INFO"
trap - EXIT
printf '[verify] Verification manifest ready: %s/BUILD-INFO\n' "$binary_dir"
