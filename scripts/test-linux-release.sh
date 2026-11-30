#!/usr/bin/env bash
set -euo pipefail

if [[ $# -lt 1 || $# -gt 2 ]]; then
	printf 'Usage: %s TARGET [BINARY_DIRECTORY]\n' "$0" >&2
	exit 64
fi

build_target=$1
binary_dir=${2:-target/$build_target/release}
binary_dir=$(cd "$binary_dir" && pwd)
printf '[startup] Checking %s on %s\n' "$build_target" "$(getconf GNU_LIBC_VERSION)"

for binary in yazi ya; do
	path="$binary_dir/$binary"
	file "$path"
	"$path" --version
	required=$(readelf --version-info "$path" | sed -n 's/.*Name: GLIBC_\([0-9.]*\).*/\1/p' | sort -Vu | tail -n 1)
	test -n "$required"
	maximum=$(printf '%s\n' "$required" 2.31 | sort -V | tail -n 1)
	test "$maximum" = 2.31
	printf '[startup] %s highest glibc symbol version: %s\n' "$binary" "$required"
done

mkdir -p "$PWD/tmp"
run_root=$(mktemp -d "$PWD/tmp/release-startup.XXXXXX")
trap 'rm -r -- "$run_root"' EXIT
mkdir -p "$run_root"/{config,state,cache,files}
cat > "$run_root/config/yazi.toml" <<'TOML'
[mgr]
filename_display = "wrap"
filename_max_lines = 2
linemode = "size"
TOML
cat > "$run_root/config/theme.toml" <<'TOML'
[mgr]
linemode = { fg = "#8a8a8a" }
stripe = { bg = "#303030" }
TOML
touch "$run_root/files/01_first.txt" "$run_root/files/02_second_long_filename_for_wrapped_release_startup_verification.txt"
cat > "$run_root/run.sh" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
stty cols 100 rows 24
exec "$YAZI_TEST_BINARY" "$YAZI_TEST_FILES"
SH

export YAZI_CONFIG_HOME="$run_root/config"
export XDG_STATE_HOME="$run_root/state"
export TMPDIR="$run_root/cache" TMP="$run_root/cache" TEMP="$run_root/cache"
export YAZI_TEST_BINARY="$binary_dir/yazi" YAZI_TEST_FILES="$run_root/files"
export TERM=xterm-256color COLORTERM=truecolor
unset NO_COLOR
printf '[startup] Checking isolated terminal rendering and clean exit\n'
if ! { sleep 3; printf q; } | timeout 20s script -q -e -c "bash '$run_root/run.sh'" "$run_root/session.log" > "$run_root/console.log"; then
	cat "$run_root/console.log" >&2
	exit 1
fi
if ! grep -Fq '48;2;48;48;48' "$run_root/session.log"; then
	cat "$run_root/console.log" >&2
	exit 1
fi
printf '[startup] TERMINAL_STARTUP_PASSED for %s\n' "$build_target"
