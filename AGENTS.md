# AI Assistant Guide for decodin

## Project Overview

`decodin` is a Rust library that decodes UTF-8 one character at a time and
tells invalid bytes from a character that is cut off at the end of the slice.

| Path | Contents |
| --- | --- |
| `src/lib.rs` | The whole crate, with `Decoded`, `decode`, and `decode_utf8` |
| `src/tests.rs` | The unit tests |
| `benches/speed.rs` | The rates next to those of the standard library |
| `fuzz/` | The fuzz target `decode`, a workspace of its own |

Read [`docs/architecture.md`](docs/architecture.md) before changing the byte
ranges or the order of the checks, and update it in the same change. Read
[`docs/claude/ci.md`](docs/claude/ci.md) before changing a workflow, Dependabot,
or the Mergify rules, or when a CI job fails.

## Commands

```sh
cargo test
cargo fmt
cargo clippy --all-targets -- -D warnings
cargo bench
cargo +nightly fuzz run decode -- -runs=100000
```

## Code Conventions

- The crate has no `unsafe`, calls no C code, and has no dependency. A new
  dependency needs the approval of the maintainer and an exact version when it
  is a dev-dependency.
- A call never panics, for any slice, and a returned length never reaches past
  the end of the slice.
- `Invalid` counts a maximal subpart as the Unicode Standard defines it, so a
  loop that writes one U+FFFD for each gives the text of
  `String::from_utf8_lossy`.
- `Incomplete` is returned only when more bytes can complete the character.
- `decode` stays small enough to be inlined into the loop of a caller. A rare
  case belongs into `decode_general`.
- Every public item has a doc comment that says what it returns and when it
  panics, and the README is the documentation of the crate. Source files carry
  no other comments. Add one only when the maintainer asks for it.
- Clippy pedantic passes with `-D warnings`, and no file adds an `#[allow]`.
- Code, tests, commits, and documentation are in English. Characters outside
  ASCII in tests are written as `\u{...}` escapes.
- A test checks one behavior and is named as a sentence.

## Pull Requests

- Commit messages and pull request titles follow Conventional Commits and are a
  single line.
- Put `!` before the colon of the title of a pull request that breaks the public
  API on purpose, such as `feat!: ...`. Without it the job `semver` fails.
- Open a pull request as soon as the change is written, formatted, and linted.
  CI runs the tests, the fuzzing, and CodeQL.
- Put the `benchmark` label on a pull request that changes `src/lib.rs`, and
  compare the head with the base. Neither function gets slower.
- Describe a change by what it does for this crate. No file, commit, or pull
  request names a project that depends on the crate.
- Only the maintainer pushes a version tag, because the tag publishes the crate.
