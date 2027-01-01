#!/bin/sh
# Build Vena and install it onto PATH. Does not read or write kubeconfig files.
# Usage: ./install.sh [--prefix DIR] [--asr en|de] [--skip-check]
set -eu
umask 022

blood_version=0.0.30
prefix=${PREFIX:-"$HOME/.local"}
asr_lang=
skip_check=0

usage() {
    cat <<'EOF'
Install Vena from this checkout.

  ./install.sh                 Build vena and install to ~/.local/bin
  ./install.sh --asr en        Also install the optional English speech helper
  ./install.sh --asr de        Also install the optional German speech helper
  ./install.sh --prefix DIR    Install binaries to DIR/bin
  ./install.sh --skip-check    Skip blood check/lint/test

The installer never touches ~/.kube/config.
EOF
}

die() {
    printf 'install.sh: %s\n' "$1" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --prefix)
            [ "$#" -ge 2 ] || die '--prefix requires a directory'
            prefix=$2
            shift 2
            ;;
        --asr)
            [ "$#" -ge 2 ] || die '--asr requires en or de'
            asr_lang=$2
            shift 2
            ;;
        --skip-check)
            skip_check=1
            shift
            ;;
        -h|--help)
            usage
            exit 0
            ;;
        *)
            die "unknown option: $1"
            ;;
    esac
done

case "$asr_lang" in
    ''|en|de) ;;
    *) die '--asr requires en or de' ;;
esac

: "${HOME:?HOME is required}"
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
bindir=$prefix/bin

os=$(uname -s)
arch=$(uname -m)
case "$os-$arch" in
    Darwin-arm64|Linux-x86_64|Linux-aarch64|Linux-arm64) ;;
    Darwin-x86_64) die 'Intel macOS has no prebuilt Blood 0.0.30 compiler.' ;;
    *) die "unsupported platform: $os $arch" ;;
esac

need() {
    command -v "$1" >/dev/null 2>&1 || die "Install $1 first."
}

need curl
need install
need mktemp
if ! command -v cc >/dev/null 2>&1 && ! command -v clang >/dev/null 2>&1; then
    die 'Install a C compiler first (Xcode CLT on macOS, Clang on Linux).'
fi

blood_ok() {
    command -v blood >/dev/null 2>&1 || return 1
    ver=$(blood --version 2>/dev/null | head -n 1)
    case "$ver" in
        "blood $blood_version"|"blood $blood_version "*) return 0 ;;
        *) return 1 ;;
    esac
}

verify_sha256() {
    if command -v sha256sum >/dev/null 2>&1; then
        printf '%s  %s\n' "$1" "$2" | sha256sum -c -
    elif command -v shasum >/dev/null 2>&1; then
        printf '%s  %s\n' "$1" "$2" | shasum -a 256 -c -
    else
        die 'A system SHA-256 tool (sha256sum or shasum) is required.'
    fi
}

if ! blood_ok; then
    if [ -x "$HOME/.blood/bin/blood" ]; then
        PATH="$HOME/.blood/bin:$PATH"
        export PATH
    fi
fi

if ! blood_ok; then
    printf 'Installing Blood %s...\n' "$blood_version"
    tmpdir=${TMPDIR:-/tmp}
    tmpdir=${tmpdir%/}
    tmp=$(mktemp -d "$tmpdir/vena-blood.XXXXXX")
    trap 'rm -rf -- "$tmp"' EXIT
    curl -fsSL --proto '=https' --tlsv1.2 https://blood-lang.org/install.sh -o "$tmp/blood-install.sh"
    # Pin the official installer bytes. A shebang check alone is not enough.
    verify_sha256 aa370ee4ec5204e7c76273840e27af55ca55a72f8171f29de323aae0ad6a2a6e "$tmp/blood-install.sh"
    head -n 1 "$tmp/blood-install.sh" | grep -q '^#!/bin/sh' || die 'Blood installer is not a shell script.'
    sh "$tmp/blood-install.sh" --version "$blood_version"
    PATH="$HOME/.blood/bin:$PATH"
    export PATH
    trap - EXIT
    rm -rf -- "$tmp"
    blood_ok || die "Blood $blood_version is required."
fi

cd "$here"
if [ "$skip_check" -eq 0 ]; then
    blood check
    blood lint
    blood test
fi

tmpdir=${TMPDIR:-/tmp}
tmpdir=${tmpdir%/}
build_dir=$(mktemp -d "$tmpdir/vena-build.XXXXXX")
trap 'rm -rf -- "$build_dir"' EXIT
blood build -o "$build_dir/vena"
mkdir -p "$bindir"
install -m 755 "$build_dir/vena" "$bindir/vena"
trap - EXIT
rm -rf -- "$build_dir"

printf 'Installed %s\n' "$bindir/vena"

if [ -n "$asr_lang" ]; then
    "$here/scripts/install-asr.sh" "$asr_lang"
fi

case ":$PATH:" in
    *":$bindir:"*) ;;
    *)
        printf '\nAdd Vena to PATH, then open a new shell:\n'
        printf '  export PATH="%s:$PATH"\n' "$bindir"
        ;;
esac

printf '\nNext:\n'
printf '  vena --help\n'
printf '  vena scan\n'
printf '  vena\n'
if [ -z "$asr_lang" ]; then
    printf '  ./install.sh --asr en    # optional local speech\n'
fi
