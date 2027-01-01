# Third-party components

The optional ASR helper vendors unmodified upstream source code, not models.

- TinyASR: [dkaraush/tinyasr](https://github.com/dkaraush/tinyasr), revision
  `82df8aaa266baacd80f54f80459028dd24e55b31`, Apache-2.0. See
  `vendor/tinyasr/LICENSE` and upstream README. Interpreted model bytes
  use the upstream CPU-only INT4 inference implementation.
- miniaudio: [mackron/miniaudio](https://github.com/mackron/miniaudio), tag
  `0.11.23`, public domain or MIT No Attribution, license in the vendored
  header. Vena selects MIT-0.
- The model installer downloads TinyASR's English/Spanish/Italian/Portuguese
  or French/German model and Silero VAD from
  [TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR),
  immutable revision `688bb321efd4609a4ff1378647faba0a6ce4e48e`. TinyASR
  models are Apache-2.0; Silero VAD is MIT. Consult the upstream model card
  for training data and attributions. Only opt-in installation needs network.
- The Cargo build helper `cc` and its transitive dependencies are locked
  in `Cargo.lock`.
