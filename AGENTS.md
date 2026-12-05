# AGENTS.md

## Project Overview

`format-mp3` is a Rust CLI tool targeting Debian 13 (`GPL-3.0-only`, Rust edition `2024`) that formats ID3 `Artist` and `Title` tags on `.mp3` files according to Spanish orthography rules (RAE / Fundéu).

## Core Principles

- **Safe by default:** Never modify ID3 tags on disk unless `--apply` is explicitly provided. Dry-run preview is the default behavior.
- **Orthographic consistency:** Preserve established rules for Spanish title casing, artist casing, lowercase internal particles (`de`, `del`, `la`, `las`, `los`, `y`, `e`, etc.), proper nouns, toponyms, verified acronyms, and valid Roman numerals.
- **Minimal, idiomatic Rust:** Keep dependencies lean (`clap`, `id3`, `regex`, `walkdir`). Avoid bloat, unrequested features, or speculative abstractions.
- **Debian packaging integrity:** Keep `Cargo.toml` (`[package.metadata.deb]`) compatible with `cargo deb` for Debian 13, installing the binary to `/usr/bin/format-mp3` (`755`) and `README.md` to `/usr/share/doc/format-mp3/README.md` (`644`).

## Verification

Run these checks after making code or packaging changes:

```bash
cargo check
cargo test
cargo build --release
cargo deb
