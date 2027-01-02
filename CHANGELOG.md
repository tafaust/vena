# Changelog

## 0.2.0

- `vena organize` drops locally verified expired client-certificate users and the contexts that used them.
- `vena organize --exclude` skips discovered kubeconfigs by path, filename, or context name.

## 0.1.0

- First Vena release: discover kubeconfigs, consolidate them without deleting sources, and switch context from a TUI or optional local speech.
- Crimson drop identity, branded `vena --help`, and a circulatory picker.
- Production switching always needs independent confirmation. Writes stay atomic and `0600`.
- Add `./install.sh` to build Vena, install it to `~/.local/bin`, and optionally set up speech.
- Discover kubeconfigs even when `current-context` names a missing context.
- Picker uses Blood Crimson, Carbon Black, and Ink White. CLI smokes run with `blood test`.
- Scan walks `~/.kube` first, shows live progress, and reports the kubeconfigs it found.
- Sources live in `app/`, `kube/`, `discover/`, `tui/`, `asr/`, and `tests/`.
- Blood sources now live under `app/`. CLI smokes stay in `tests/`.
- Pin Blood 0.0.30 and Rust 1.101.0 with asdf. GitHub Actions install those toolchains from `.tool-versions`.
- Help and the picker show a vein-cut blood drop.
- CLI reports use aligned labels, and the README shows a video for each command.
- `vena asr` can drive scan, organize, merge, verify, and the picker from a closed spoken command list.
- Rename `vena rotate` to `vena verify`. The command checks current credentials with `kubectl auth whoami`.
- Spoken commands tolerate common ASR misses such as “scan cube”, and a missed listen no longer ends the session.
- README section links are a single centered text menu.
- `vena asr` waits for speech instead of a fixed window, and shows recognized words as they arrive.
- `vena organize` scans `$HOME` by default and reports that root.
- `vena merge` refuses exec/auth-provider configs and never overwrites an existing cluster, user, or context name.
- Relative import paths stay inside the source directory. The Blood installer is SHA-256 pinned. Speech uses `~/.local/bin/vena-asr` unless an absolute helper path is given.
- GitHub Pages site with a landing page, command docs, ASCII background, and a sponsor hint.
- Add `./uninstall.sh` to remove the installed binary, speech helper, and local models without touching kubeconfig.
- Embed README demos as animated WebP so GitHub can render them.
- Embed README demos as GitHub-hosted MP4 so the videos play inline.
- Put README demo URLs on their own lines so signed-in GitHub visitors can play them.
- Show the README banner as an animated GIF.
