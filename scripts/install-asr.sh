#!/bin/sh
# Optional ASR installation. No kubeconfig or microphone access.
# Usage: ./scripts/install-asr.sh [en|de]
set -eu
umask 077
case "${1:-en}" in
    en) lang=en; model=en-es-it-pt.tzf.gz; model_sha=7f2dcfcf16abd076769291aff538afa48ae08697c1ec69b90c7b9896f28b2e20; model_plain=93d31b5893148bc52012611ad0075fd84d1b51eee5b32bac8fca39fa1c8afdf3 ;;
    de) lang=de; model=fr-de.tzf.gz; model_sha=bad824503ae2250abab9004e36e863746e540209e01200a2294314e185a6b226; model_plain=18d414e8063fc51930fde88790432d1072043f8a23962c494371471d3cdbb4dc ;;
    *) printf '%s\n' 'Usage: install-asr.sh [en|de]' >&2; exit 2 ;;
esac
test "$#" -le 1
case "$(uname -s)" in Darwin|Linux) ;; *) echo 'Only macOS and Linux are supported.' >&2; exit 2 ;; esac
for cmd in cargo curl gzip install; do
    command -v "$cmd" >/dev/null 2>&1 || { echo "Install $cmd first." >&2; exit 2; }
done
: "${HOME:?HOME is required}"
base="$HOME/.local/share/vena/models"
dest="$base/$lang"
bin="$HOME/.local/bin"
here=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
revision=688bb321efd4609a4ff1378647faba0a6ce4e48e
url="https://huggingface.co/TelegramMessenger/TinyASR/resolve/$revision/models"
vad_sha=4f4fd094f7d05a852d037c5c190c91fd2c0b87047f4f788da63ad7322e7fbc13
vad_plain=f6f4407b41e05e277e7f5cfd9b9ae957b1dfe763c6076a934734c0b448e09b31

verify() {
    if command -v sha256sum >/dev/null 2>&1; then
        printf '%s  %s\n' "$1" "$2" | sha256sum -c -
    elif command -v shasum >/dev/null 2>&1; then
        printf '%s  %s\n' "$1" "$2" | shasum -a 256 -c -
    else
        echo 'A system SHA-256 tool (sha256sum or shasum) is required.' >&2
        exit 2
    fi
}
mkdir -p "$base" "$bin"
if [ -e "$dest" ] || [ -L "$dest" ]; then
    echo "Keeping existing model directory: $dest"
    test -f "$dest/model.tzf" && test -f "$dest/silero_vad.onnx" || {
        echo 'Existing directory is incomplete; move it aside manually.' >&2
        exit 2
    }
    verify "$model_plain" "$dest/model.tzf"
    verify "$vad_plain" "$dest/silero_vad.onnx"
else
    tmp=$(mktemp -d "$base/.install-$lang.XXXXXX")
    trap 'rm -rf -- "$tmp"' EXIT
    trap 'exit 1' HUP INT TERM
    curl -fL --retry 2 --max-time 300 "$url/$model" -o "$tmp/model.tzf.gz"
    curl -fL --retry 2 --max-time 300 "$url/silero_vad.onnx.gz" -o "$tmp/silero_vad.onnx.gz"
    verify "$model_sha" "$tmp/model.tzf.gz"
    verify "$vad_sha" "$tmp/silero_vad.onnx.gz"
    gzip -dc "$tmp/model.tzf.gz" > "$tmp/model.tzf"
    gzip -dc "$tmp/silero_vad.onnx.gz" > "$tmp/silero_vad.onnx"
    verify "$model_plain" "$tmp/model.tzf"
    verify "$vad_plain" "$tmp/silero_vad.onnx"
    rm "$tmp/model.tzf.gz" "$tmp/silero_vad.onnx.gz"
    if [ -e "$dest" ] || [ -L "$dest" ]; then
        echo 'A model directory appeared during setup; leaving it untouched.' >&2
        exit 2
    fi
    mv "$tmp" "$dest"
    trap - EXIT HUP INT TERM
fi
cargo build --locked --release --manifest-path "$here/asr-helper/Cargo.toml" --target-dir "$here/asr-helper/target"
install -m 755 "$here/asr-helper/target/release/vena-asr" "$bin/vena-asr"
printf 'Installed %s and %s\n' "$bin/vena-asr" "$dest"
if command -v vena >/dev/null 2>&1; then
    printf 'Try: vena asr --language %s --preview\n' "$lang"
else
    printf '%s\n' 'vena is not on PATH yet. Build and install the CLI, then retry:'
    printf '%s\n' '  blood build -o vena'
    printf '  install -m 755 vena %s/vena\n' "$bin"
    printf '  vena asr --language %s --preview\n' "$lang"
fi
if [ "$lang" = en ]; then
    printf '%s\n' 'German needs a second model: ./scripts/install-asr.sh de'
fi
