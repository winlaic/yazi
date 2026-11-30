#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 3 ]]; then
	printf 'Usage: %s TARGET [BINARY_DIRECTORY] [RELEASE_NOTES]\n' "$0" >&2
	exit 64
fi

build_target=$1
binary_dir=${2:-target/$build_target/release}
release_notes=${3:-}
artifact_name="yazi-$build_target"
artifact_dir="$PWD/target/release-artifacts"

printf '[package] Starting package for %s\n' "$build_target"
source_commit=$(git rev-parse --short HEAD)
for binary in yazi ya; do
	test -x "$binary_dir/$binary"
	version=$("$binary_dir/$binary" --version)
	printf '[package] %s\n' "$version"
	if [[ "$version" != *"($source_commit "* ]]; then
		printf '[package] Binary revision does not match source commit %s\n' "$source_commit" >&2
		exit 1
	fi
done
if [[ -n "$release_notes" ]]; then
	test -f "$release_notes"
fi

mkdir -p "$PWD/tmp" "$artifact_dir"
staging=$(mktemp -d "$PWD/tmp/release-package.XXXXXX")
trap 'rm -r -- "$staging"' EXIT

package_dir="$staging/$artifact_name"
mkdir -p "$package_dir/completions" "$package_dir/docs"
cp "$binary_dir/yazi" "$binary_dir/ya" README.md LICENSE "$package_dir/"
cp yazi-boot/completions/* yazi-cli/completions/* "$package_dir/completions/"
cp docs/filename-display.md "$package_dir/docs/"
if [[ -n "$release_notes" ]]; then
	cp "$release_notes" "$package_dir/RELEASE-NOTES.md"
fi

printf '[package] Archiving binaries, completions, and documentation\n'
(
	cd "$staging"
	zip -q -r "$artifact_name.zip" "$artifact_name"
)
mv "$staging/$artifact_name.zip" "$artifact_dir/$artifact_name.zip"
printf '[package] Package ready: %s/%s.zip\n' "$artifact_dir" "$artifact_name"
