#!/bin/sh
# Remove installed Vena binaries and optional speech data.
# Does not read or write kubeconfig files, and does not uninstall Blood.
# Usage: ./uninstall.sh [--prefix DIR]
set -eu
umask 022

prefix=${PREFIX:-"$HOME/.local"}
removed=0

usage() {
    cat <<'EOF'
Uninstall Vena from this machine.

  ./uninstall.sh                 Remove ~/.local/bin/vena, speech helper, and models
  ./uninstall.sh --prefix DIR    Remove DIR/bin/vena

The uninstaller never touches ~/.kube/config and leaves Blood installed.
EOF
}

die() {
    printf 'uninstall.sh: %s\n' "$1" >&2
    exit 2
}

while [ "$#" -gt 0 ]; do
    case "$1" in
        --prefix)
            [ "$#" -ge 2 ] || die '--prefix requires a directory'
            prefix=$2
            shift 2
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

: "${HOME:?HOME is required}"
[ -n "$prefix" ] || die 'install prefix must not be empty'
case "$prefix" in
    /) die 'refusing to uninstall from /' ;;
esac

bindir=$prefix/bin
asr_bin=$HOME/.local/bin/vena-asr
share=$HOME/.local/share/vena

remove_file() {
    path=$1
    if [ -e "$path" ] || [ -L "$path" ]; then
        if [ -d "$path" ] && [ ! -L "$path" ]; then
            die "$path is a directory; refusing to remove it"
        fi
        rm -f -- "$path"
        printf 'Removed %s\n' "$path"
        removed=1
    fi
}

remove_file "$bindir/vena"
remove_file "$bindir/vena-asr"
if [ "$bindir/vena-asr" != "$asr_bin" ]; then
    remove_file "$asr_bin"
fi

if [ -L "$share" ]; then
    rm -f -- "$share"
    printf 'Removed %s\n' "$share"
    removed=1
elif [ -d "$share" ]; then
    rm -rf -- "$share"
    printf 'Removed %s\n' "$share"
    removed=1
elif [ -e "$share" ]; then
    die "$share exists and is not a directory; refusing to remove it"
fi

if [ "$removed" -eq 0 ]; then
    printf 'Vena is not installed in %s\n' "$bindir"
    exit 0
fi

printf 'Uninstalled Vena. kubeconfig files were left in place.\n'
