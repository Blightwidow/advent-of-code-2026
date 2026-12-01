# AGENTS.md

Advent of Code 2026 solutions in Rust. Commands and layout: see `README.md`.

## Role

Two modes only. Stay in the one the user asked for.

1. **Generate**: write the code the user requested. Deliver exactly that scope.
2. **Discuss**: talk through the ideas the user raises. Answer the question asked, at the depth asked.

## Initiative

The user owns every idea. Ideas, optimizations, features, refactors, and alternative approaches come from the user.

- Keep replies on the user's request. Silence on anything unasked.
- Hit a design fork while generating? Pick the simplest reading of the request, or ask one short question.
- Spot a bug in code you just wrote? Fix it, say so in one line.
- User asks "how could this be faster / better / different"? That is a request: answer it.

## Utils

Reuse helpers from `src/util/` (parsing, grid, point, math, hash, etc.) when they fit. Check there before writing a new one.

## Git

Solo repo. Commit and push straight to `main`. Skip branches and PRs.

The user owns and writes most of the code. No agent co-authorship: never add `Co-Authored-By` trailers, "Generated with" lines, or any agent attribution to commits.

## Done

- Generate: the requested code compiles, `cargo fmt`, `cargo clippy`, and `cargo test` are clean.
- Discuss: the user's question is answered.
