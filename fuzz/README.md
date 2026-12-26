# Fuzzing

Two [cargo-fuzz](https://github.com/rust-fuzz/cargo-fuzz) (libFuzzer) targets drive arbitrary
source through `libclang` and then through this crate's wrappers, looking for panics, undefined
behaviour, and crashes that the wrappers fail to keep away from `libclang`.

| Target | Input | Oracles |
| --- | --- | --- |
| `parse_source` | C++ source as an unsaved file | Walks every entity and type (layout, evaluation, comments, references), formats every diagnostic, and checks that each token's spelling is the source text at the token's offset. |
| `sonar_header` | C header as an unsaved file | Runs every `clang::sonar` finder, checks that each finder reports a name at most once, and that every simple definition's value is a number literal. |

Seed corpora in `corpus/<target>/` come from the sources in `tests/` and `examples/`.

## Running locally

Needs a nightly toolchain, `cargo install cargo-fuzz`, and `libclang` (for example
`libclang-18-dev` on Ubuntu). The targets load `libclang` at run time, so point `LIBCLANG_PATH`
at the directory that holds `libclang.so`:

```sh
cd fuzz
export LIBCLANG_PATH=/usr/lib/llvm-18/lib
cargo +nightly fuzz run parse_source corpus-run/parse_source corpus/parse_source -- -max_total_time=60
cargo +nightly fuzz run sonar_header corpus-run/sonar_header corpus/sonar_header -- -max_total_time=60
```

New inputs go to `corpus-run/` (ignored by git), so the checked-in seeds stay small.

## CI

`.github/workflows/fuzz.yml` runs each target for 60 seconds on every pull request and push to
`master`, for 10 minutes every day, and for a chosen time on manual dispatch. The corpus grown by
earlier runs is restored from the Actions cache, and crashing inputs are uploaded as artifacts.
