# SigmaOS-aur-helper

> AUR helper for SigmaOS package management — yay/paru-class functionality

Searches, builds, and installs packages from the Arch User Repository
through SigmaOS's pacman-compatible layer, with dependency resolution and
local build caching.

## Details

- **Kind:** binary (`sigmaos-aur`) + library (`sigmaos_aur_helper`)
- **Language:** Rust
- **Maturity:** Implemented — compiles and passes AAA unit tests
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-aur <search|info|install|build|clean> [pkg...]
sigmaos-aur --help
```

Sources live in `src/aur.rs` (RPC/search), `src/package.rs` (PKGBUILD
metadata), `src/cli.rs` (command surface).

## What's next

Hardware and runtime integration — see `COMPONENT.toml`.

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman)
- [SigmaOS-pkgbuild](https://github.com/AaryanSinghChauhan09/SigmaOS-pkgbuild)
