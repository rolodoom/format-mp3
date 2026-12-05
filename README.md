# format-mp3

A CLI tool written in Rust for Debian to format MP3 ID3 `Artist` and `Title` tags using Spanish orthography rules.

## Status

[![GitHub license](https://img.shields.io/badge/license-GPL--3.0-blue)](https://raw.githubusercontent.com/rolodoom/format-mp3/master/LICENSE)

## Features

- Format MP3 ID3 `Artist` and `Title` tags following Spanish orthography rules (RAE / Fundéu).
- Handle proper nouns, toponyms, verified acronyms, Roman numerals, and lowercase particles (`de`, `del`, `la`, `y`, `e`, etc.).
- Scan folders recursively with `-r` / `--recursive`.
- Run in dry-run mode by default; write changes to disk only when `--apply` is passed.

## Installation

Download the latest `.deb` package from [GitHub Releases](https://github.com/rolodoom/format-mp3/releases) and install it:

```bash
sudo apt install ./format-mp3_*.deb
```
