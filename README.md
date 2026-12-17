# patrick-hand-rs

[![Version](https://img.shields.io/badge/version-0.1.0-f5b700.svg)](https://github.com/smearor/patrick-hand-rs)
[![Rust Edition](https://img.shields.io/badge/rust-2024-00a1e4.svg)](https://doc.rust-lang.org/edition-guide/rust-2024/index.html)
[![License](https://img.shields.io/badge/license-MIT-04e762.svg)](LICENSE)
[![Font](https://img.shields.io/badge/font-OFL-dc0073.svg)](crates/patrick-hand/assets/FONT-LICENSE.txt)

The [Patrick Hand](https://fonts.google.com/specimen/Patrick+Hand) typeface as embedded font assets for the
Smearor ecosystem — compiled into the binary, ready for fontconfig
registration via `smearor-commons-font`.

## Usage

```toml
[dependencies]
patrick-hand = { git = "https://github.com/smearor/patrick-hand-rs", features = ["all"] }
```

```rust
patrick_hand::PATRICK_HAND.install_app("my-app");
```

Or a hand-picked set:

```rust
patrick_hand::PATRICK_HAND_REGULAR.install(&dir);
```

## Variants

| Feature | Constant | File |
|---|---|---|
| `regular` | `PATRICK_HAND_REGULAR` | `PatrickHand-Regular.ttf` |
| `all` | `PATRICK_HAND` (`EmbeddedFonts`) | the whole set |

## License

- Crate source: [MIT](LICENSE)
- Patrick Hand font files: [SIL Open Font License 1.1](crates/patrick-hand/assets/FONT-LICENSE.txt),
  upstream at <https://fonts.google.com/specimen/Patrick+Hand>
