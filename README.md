<img src="./.assets/christmas_ferris.png" width="164">

# 🎄 Advent of Code 2026

Solutions for [Advent of Code](https://adventofcode.com/) in [Rust](https://www.rust-lang.org/).

<!--- advent_readme_stars table --->

<!--- benchmarking table --->

---

## Setup

1.  Install the [Rust toolchain](https://www.rust-lang.org/tools/install).
2.  (recommended) Install [rust-analyzer](https://rust-analyzer.github.io/manual.html) in your editor.
3.  (optional) Install [`aoc-cli`](https://github.com/scarvalhojr/aoc-cli/) for download / read / submit: `cargo install aoc-cli --version 0.12.0`
4.  (optional, needed by `aoc-cli`) Put your Advent of Code `session` cookie in `~/.adventofcode.session`. Cookie expires after ~1 month.

The year is set by `AOC_YEAR` in [`.cargo/config.toml`](./.cargo/config.toml) (currently `2026`).

## Usage

```sh
cargo scaffold <day>   # create src/bin/<day>.rs + empty input / example files (--download to also fetch input)
cargo download <day>   # download input + puzzle description (needs aoc-cli)
cargo read <day>       # print puzzle description (needs aoc-cli)
cargo today            # scaffold + download + read the current day (December only)
cargo solve <day>      # run solution on real input (--release, --submit <part>, --dhat)
cargo all              # run all solutions
cargo time <day>       # benchmark (--all, --store to write into this README)
cargo test             # run tests (--bin <day> to scope)
cargo fmt              # format
cargo clippy           # lint
```

Solutions live in `./src/bin/`, inputs in `./data/inputs/`, examples in `./data/examples/`. Every solution has tests running against its example file. Since 2025, Advent of Code runs 12 days.

## Progress tracking (optional)

A [GitHub action](https://github.com/k2bd/advent-readme-stars) updates the stars table above.

Repository secrets: `AOC_USER_ID`, `AOC_YEAR` (`2026`), `AOC_SESSION`.
Repository variable: `AOC_ENABLED` = `true`.

Then run the _Update readme ⭐️ progress_ workflow manually, or uncomment its `schedule` trigger.

## Template

This repo is based on [fspoettel/advent-of-code-rust](https://github.com/fspoettel/advent-of-code-rust). Copy it directly from there.

## Utils

Thanks to [@maneatingape](https://github.com/maneatingape/advent-of-code-rust) for utils reused here.
