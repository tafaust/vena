<div align="center">

<!--
<img alt="Vena" src="assets/vena-logo.png" width="420">
//--> 

<img alt="Vena banner" src="assets/vena-banner.gif" width="800">

**Kubernetes kubeconfig manager.**<br>
Find every kubeconfig, merge without deleting sources, switch context from a TUI or your voice.

<a href="https://tafaust.github.io/vena/"><img alt="Site" src="https://img.shields.io/badge/site-tafaust.github.io%2Fvena-DC1F3A?labelColor=090909"></a>
<a href="https://github.com/tafaust/vena/actions/workflows/ci.yml"><img alt="CI" src="https://img.shields.io/github/actions/workflow/status/tafaust/vena/ci.yml?branch=main&label=CI&labelColor=090909&color=DC1F3A"></a>
<img alt="Blood 0.0.30" src="https://img.shields.io/badge/Blood-0.0.30-DC1F3A?labelColor=090909">
<img alt="macOS Apple Silicon and Linux" src="https://img.shields.io/badge/macOS%20arm64%20%7C%20Linux-E3E1DD?labelColor=090909">
<a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-DC1F3A?labelColor=090909"></a>
<a href="https://github.com/sponsors/tafaust"><img alt="GitHub Sponsors" src="https://img.shields.io/badge/Sponsor-tafaust-DC1F3A?labelColor=090909&logo=github"></a>
<a href="https://ko-fi.com/tafaust"><img alt="Support on Ko-fi" src="https://img.shields.io/badge/Support%20on-Ko--fi-FF5E5B?labelColor=090909&logo=ko-fi&logoColor=white"></a>
<br>
<a href="https://www.producthunt.com/products/vena-2?embed=true&amp;utm_source=badge-featured&amp;utm_medium=badge&amp;utm_campaign=badge-vena-2" target="_blank" rel="noopener noreferrer"><img alt="Vena - Kubernetes kubeconfig manager | Product Hunt" width="250" height="54" src="https://api.producthunt.com/widgets/embed-image/v1/featured.svg?post_id=1395791&amp;theme=light&amp;t=1798891123553"></a>

<p align="center">
<a href="https://tafaust.github.io/vena/">Site</a> · <a href="https://tafaust.github.io/vena/docs/">Docs</a> · <a href="#install">Install</a> · <a href="#vena">vena</a> · <a href="#vena-scan">scan</a> · <a href="#vena-organize">organize</a> · <a href="#vena-merge">merge</a> · <a href="#vena-verify">verify</a> · <a href="#vena-asr">asr</a>
</p>

Vena walks your home directory for real kubeconfig files, consolidates them into `~/.kube/config`, and lets you switch context. Originals stay where they are. Production names always need a second confirmation.

Written in [Blood](https://blood-lang.org/). One binary. Local speech is optional.

</div>

## Install

```sh
git clone https://github.com/tafaust/vena.git
cd vena
./install.sh
```

<div align="center">

The installer builds `vena` and copies it to `~/.local/bin/vena`. If that directory is missing from `PATH`, it prints the export line.

</div>

```sh
./install.sh --asr en     # optional English speech helper
./install.sh --asr de     # optional German speech helper
```

<div align="center">

Requirements: macOS Apple Silicon or Linux, a C compiler, Blood 0.0.30. The installer fetches Blood if needed. Intel macOS is unsupported.

The installer never reads or writes kubeconfig files.

</div>

```sh
./uninstall.sh
```

<div align="center">

The uninstaller removes `vena`, `vena-asr`, and local speech models. It never reads or writes kubeconfig files, and it leaves Blood installed.

If your shell sets `KUBECONFIG` to anything other than `~/.kube/config`, vena refuses to run. Unset it first.

</div>

## vena

Open the circulatory picker. `vena tui` is the same screen, with optional `--namespace`.

```sh
vena
vena tui --namespace monitoring
```

<div align="center">

https://github.com/user-attachments/assets/64297cd3-ed9d-4f96-9293-99de80802122

| Key | Action |
|---|---|
| `j` / `k` / arrows | Move |
| `/` | Search context, cluster, and namespace |
| `Enter` | Switch |
| `n` | Edit namespace |
| `Esc` | Cancel search or editing |
| `q` | Quit |
| `y` | Confirm a production switch |

Each row shows cluster, namespace, and certificate expiry when local OpenSSL inspection succeeds.

</div>

## vena scan

Read-only discovery. A file is a kubeconfig because of its structure, not its name.

```sh
vena scan
vena scan --root "$HOME/Downloads"
```

<div align="center">

https://github.com/user-attachments/assets/05e01e35-f65d-438c-803c-ccf63d1c4b72

That includes `~/.kube/configs`, extensionless names such as `cluster_config`, and nested folders. Hidden directories are included. Symlinks are skipped. The managed config and `config.bak` are skipped. `~/.kube` is walked first. Common caches and macOS `~/Library` are skipped unless you pass `--all`. On a terminal, scan prints live progress. A stale `current-context` does not hide the file.

</div>

## vena organize

Preview consolidation from `$HOME`, then write `~/.kube/config` with `--apply`. Pass `--root` to scan a different directory.

```sh
vena organize
vena organize --include Downloads/staging.yaml --apply
vena organize --exclude old.yaml --exclude staging --apply
vena organize --embed-certs --prefer-newer-certs --apply
vena organize --trust-plugins --apply
```

<div align="center">

https://github.com/user-attachments/assets/e991c268-0f0f-45f5-ae18-23319a022a33

https://github.com/user-attachments/assets/db40e52e-57fd-4623-8209-1511b016672a

Duplicates are decided by cluster settings and credential bodies, not filenames. Colliding names stay as `~2`, `~3`, …. `--include` keeps only the listed files. `--exclude` skips discovered kubeconfigs by path, filename, or context name. Auth plugins stay out until `--trust-plugins`. Certificate checks use `/usr/bin/openssl`. Private keys go in on stdin. A newer certificate wins only when identity and dates agree, and only with `--prefer-newer-certs`. Expired client certificates that OpenSSL can verify are dropped with the contexts that used them. Tokens, plugins, and unreadable certificates stay. `--no-certs` skips that inspection.

Safety caps: 2,000,000 visited files, 512 candidates, 64 MiB retained text, 16 MiB per file. A truncated scan cannot be applied.

</div>

## vena merge

Import named entries from one file. Existing names stay unchanged; colliding imports are stored as `~2`, `~3`, …. Files with exec or auth-provider users are refused.

```sh
vena merge ~/Downloads/staging.yaml
```

<div align="center">

https://github.com/user-attachments/assets/6a0c4baf-81f5-41a4-afef-254ec9d868bd

</div>

## vena verify

Check the current context with `kubectl auth whoami`. Certificate date rotation is an organize policy, not this command. The cluster must be reachable.

```sh
vena verify
```

<div align="center">

https://github.com/user-attachments/assets/e5a557cf-dbf8-4b57-8dbe-bcc32db0e81a

</div>

## vena asr

Control Vena from local speech. Install the helper first. On a terminal, `vena asr` waits for speech, shows the words as they are recognized, and keeps listening until you say `quit`. Spoken phrases map to a closed command list: `scan`, `organize`, `apply`, `merge NAME`, `verify`, `picker`, `help`, or a context switch. Apply, merge, fuzzy matches, and production switches still need keyboard confirmation. Speech never becomes a shell command.

```sh
vena asr
vena asr --preview
vena asr --language de --preview
vena asr --text "scan"
vena asr --text "switch to staging" --preview
```

<div align="center">

https://github.com/user-attachments/assets/1aabf8c0-17ee-4022-8cd3-dfcb7ff263e3

</div>

## Safety

<div align="center">

**Security is the default.** Vena treats every kubeconfig as hostile input, keeps secrets local, and writes only after an explicit apply.

| Guard | Rule |
|---|---|
| **Read-only discovery** | Scan and preview never write. |
| **Explicit apply** | Consolidation writes `~/.kube/config` only when you pass `--apply`. |
| **Hardened writes** | Updates are atomic and `0600`. A concurrent edit is refused, and the previous file stays intact. |
| **Secret hygiene** | Tokens and private keys stay out of logs. |
| **Plugin isolation** | Discovery never runs auth plugins. `vena merge` refuses exec/auth-provider configs. Organize keeps them out until `--trust-plugins`. |
| **No shell handoff** | YAML and speech transcripts are never passed through a shell. |
| **Hostile YAML rejected** | Anchors, aliases, merge keys, duplicate keys, and explicit tags are rejected. |
| **Production lock** | Switching to a production context always needs a separate confirmation. |

</div>

## Develop

```sh
asdf plugin add blood https://github.com/aognio/asdf-blood.git
asdf plugin add rust https://github.com/asdf-community/asdf-rust.git
asdf install
blood check
blood lint
blood test
blood build -o vena
```

<div align="center">

`.tool-versions` pins Blood 0.0.30 and Rust 1.101.0. Sources live in `app/`. CLI smokes live in `tests/`. `*_tests.blood` files sit next to the code they cover.

## Sponsors

If Vena helped you, a star or a sponsorship keeps the work going.

<a href="https://github.com/sponsors/tafaust"><img alt="GitHub Sponsors" src="https://img.shields.io/badge/GitHub%20Sponsors-tafaust-DC1F3A?labelColor=090909&logo=github"></a>
<a href="https://ko-fi.com/tafaust"><img alt="Support on Ko-fi" src="https://img.shields.io/badge/Support%20on-Ko--fi-FF5E5B?labelColor=090909&logo=ko-fi&logoColor=white"></a>
<a href="https://github.com/tafaust/vena/stargazers"><img alt="GitHub stars" src="https://img.shields.io/github/stars/tafaust/vena?labelColor=090909&color=DC1F3A"></a>

## License

MIT. See [LICENSE](LICENSE). The drop-and-wordmark is original artwork, not an official Blood or Kubernetes logo.

<a href="https://github.com/tafaust"><img alt="Made with love in Germany" src="https://img.shields.io/badge/Made%20with%20%E2%9D%A4%EF%B8%8F%20in-Germany-DC1F3A?labelColor=090909"></a>

</div>
