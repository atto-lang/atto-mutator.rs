# Measure boundary mutation coverage

For a strict less-than predicate, evaluate three mutants against supplied test inputs. A mutant is killed if at least one input distinguishes it from the original.

## Input

Begin with `lt INTEGER` and provide one or more `case INTEGER` lines.

## Run

```sh
cargo run --locked < examples/input.txt
```

Expected stdout:

```text
le survived
ge killed
false killed
```

Run the tests with `cargo test --locked`.

## Current scope

This is a comparison mutation harness. Source mutation, compiler execution and span attribution are future work.

This project covers the scope proposed under `atto-mutation.rs`.

## Input limits

Standard input is limited to 1 MiB.
