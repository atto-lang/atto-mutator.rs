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

## CLI contract

Standalone source invocation: `cargo run --locked < examples/input.txt`. Input is a declared strict-less-than predicate and integer cases; output reports killed/survived mutants. This is a bounded fixture evaluator, not mutation of compiled guest source. No qualified launcher route is established.

### Specification and qualification

Follow candidate v1 [command inventory](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/commands-v1.md), [dispatch](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/dispatch-v1.md), [Rust layout](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/repository-layout-v1.md), [distribution](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/cli-manifest-v1.md) and [conformance](https://github.com/atto-lang/atto-cli-spec.md/blob/35de2dfed406db2ad4b74a78ce99ae7b6ff81362/spec/conformance-v1.md). The [recovered command reference PR](https://github.com/atto-lang/atto-cli-spec.md/pull/6) is a separate draft inventory. Source invocation above is README evidence, not a complete parser audit or executed qualification. Component-specific arguments belong to the Rust component; document all options, defaults, input/output and exit contracts before release. A descriptor or a help response alone is not managed release admission; direct and launcher-mediated real operations require executed positive and negative fixtures. Unsupported/not-executed are not passes.
