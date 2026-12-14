# Architecture

This repository is a polyglot monorepo: one specification, one set of
canonical data and fixtures, and one independently released package per
language. There is a single `main` branch; work happens on short-lived
feature branches.

```text
            shared/mappings/*.json ──► scripts/generate-mappings.mjs
                     │                       │
                     │            ┌──────────┴───────────┐
                     │            ▼                      ▼
                     │   packages/typescript/src   packages/rust/src/mappings.rs
                     │   (marked regions)           (whole file)
                     ▼
  shared/specification.md  ◄── normative rules every implementation follows
  shared/fixtures/*.json   ──► Jest (packages/typescript/tests/fixtures.test.ts)
                           ──► cargo test (packages/rust/tests/fixtures.rs)
                           ──► scripts/verify-parity.mjs (TS vs Rust, + random cases)
```

## Principles

1. **The specification is the contract.** `shared/specification.md` defines
   input syntax, rounding, range, word order, formatting, configuration and
   error codes. Implementations may differ in API shape, never in output.
2. **Canonical data lives once.** Number words, scales, language defaults,
   digits, limits and error messages are UTF-8 JSON in `shared/mappings`. Large
   values are strings, so no consumer loses precision.
3. **Packages are self-contained.** The generator compiles the JSON into native
   constants that are committed. Published packages read no files, parse no
   JSON and need no network at runtime. CI fails if generated code is stale
   (`generate-mappings.mjs --check`).
4. **Fixtures prove conformance.** Every implementation runs every case in
   `shared/fixtures`. Fixtures describe inputs as strings plus an `inputType`,
   so they are lossless in every language.
5. **Independent releases.** Each package has its own version, changelog and
   tag prefix, and can be built, tested and published on its own.

## Shared data

| Path | Purpose |
| --- | --- |
| `shared/mappings/numbers.json` | Words for 0–99. |
| `shared/mappings/scales.json` | Scales 10²–10³⁹ with key, exponent and exact value. |
| `shared/mappings/languages.json` | Default currency and decimal words per language. |
| `shared/mappings/digits.json` | ASCII ↔ Devanagari digits. |
| `shared/mappings/rules.json` | Maximum integer, rounding parameters, error codes and messages. |
| `shared/fixtures/*.json` | Conformance cases (format in specification §12). |
| `shared/schema/*.json` | JSON Schemas; enforced by `scripts/validate-shared.mjs`. |

The generator also checks invariants that a schema cannot express: 100
consecutive number words, ascending two-digit scale groups, a maximum
consistent with the top scale, and words that are trimmed and singly spaced.

## How generation works

- **TypeScript:** the data regions of `numberMappings.ts`, `scaleMappings.ts`,
  `configUtils.ts` and `numberUtils.ts` sit between
  `// @generated-begin <name>` and `// @generated-end <name>` markers, and only
  those regions are rewritten. Hand-written code, public exports and the
  emitted `.d.ts` files are unchanged, which keeps npm consumers unaffected.
- **Rust:** `packages/rust/src/mappings.rs` is generated in full, including
  the public `Scale` enum and `MAX_SUPPORTED_INTEGER`. It is excluded from
  `rustfmt` so the generator's output stays byte-stable.

## Implementations

### TypeScript (`packages/typescript`)

The original implementation, kept API-compatible with every published
version. `BaseConverter` converts with `BigInt`, `validationUtils` parses and
rounds, and a bounded LRU cache stores results. Built with `tsc` to CommonJS
plus declarations, and tested with Jest.

### Rust (`packages/rust`)

| Module | Role |
| --- | --- |
| `validation.rs` | The sealed `Numeric` input trait, ECMAScript whitespace trimming, syntax parsing (§2), `is_valid_number`. |
| `decimal.rs` | Exact evaluation: at most 41 integer digits in a fixed array, half-up rounding from the first three fraction digits, carries. Exponents never materialise. |
| `converter.rs` | Group decomposition (§5), decimal and currency words, whitespace rules (§9). |
| `config.rs` | `ConverterConfig`, `Language`, `WordMapping`, `CustomUnits`, `CustomScales`, default resolution. |
| `unicode.rs` | Digit transliteration. |
| `error.rs` | `ConversionError` with shared codes and messages. |
| `mappings.rs` | Generated tables. |

There is deliberately no cache or global state: a conversion costs well under
a microsecond, which is cheaper than hashing a cache key, and pure functions
are trivially thread-safe.

## Testing layers

1. **Implementation tests:** Jest suites and Rust unit and API tests,
   including a recursive reference converter, concurrency tests, and hostile
   input.
2. **Shared fixtures:** the same 500+ cases in both languages.
3. **Differential testing:** `verify-parity.mjs` feeds the fixtures plus
   seeded pseudo-random inputs (numbers, floats, integers, configs, junk) to
   both implementations and requires identical results. CI uses a different
   seed on every run.
4. **Distribution checks:** `verify-packages.mjs` packs both packages, checks
   the archive contents, and uses them from fresh consumer projects offline.

## CI/CD

| Workflow | Trigger | Purpose |
| --- | --- | --- |
| `typescript-ci.yml` | changes to the TS package, shared data or scripts | typecheck, test, build, pack on Node 18–24; runtime smoke test on Node 14/16 |
| `rust-ci.yml` | changes to the Rust package, shared data or scripts | fmt, clippy, docs, tests on Linux/macOS/Windows, MSRV, package |
| `parity-ci.yml` | changes to any package, shared data or scripts | generated-code freshness, data validation, fixtures, differential test, distributability |
| `publish-npm.yml` | tag `npm-vX.Y.Z` | verify tag = `package.json` version, test, publish (OIDC), GitHub Packages, GitHub release |
| `publish-crate.yml` | tag `rust-vX.Y.Z` | verify tag = `Cargo.toml` version, test, publish (OIDC or token), GitHub release |

Workflows default to `contents: read`; only publishing jobs get
`id-token: write`, `packages: write` or `contents: write`, and they run in
protected environments.

## Adding a language

To add, say, Python under `packages/python/`:

1. **Package:** create a self-contained, independently buildable project with
   its own manifest, `README.md`, `CHANGELOG.md` and `LICENSE`.
2. **Generated data:** add an emitter for the new language to
   `scripts/generate-mappings.mjs`, so it writes, for example,
   `packages/python/src/digit_to_words_nepali/_mappings.py`. Commit the output.
   Do not read the JSON at runtime.
3. **Implementation:** follow `shared/specification.md`. Pay particular
   attention to §2.3 (ECMAScript whitespace), §2.4 (bounded exponents), §3
   (exact rounding) and §2.1 (float digits, ties to even).
4. **Fixtures:** write a small case evaluator mirroring
   `packages/rust/tests/support/cases.rs` and run every `shared/fixtures` case
   in the package's test suite.
5. **Parity:** add a CLI entry point like `packages/rust/examples/parity.rs`
   and extend `scripts/verify-parity.mjs` to call it.
6. **CI/CD:** add `<lang>-ci.yml` (path-filtered like the others) and
   `publish-<registry>.yml` triggered by a new tag prefix (`py-vX.Y.Z`), with a
   tag/manifest version check, a protected environment and trusted
   publishing where the registry supports it (PyPI does).
7. **Docs:** add the package to the tables in `README.md` and here.

Ecosystem notes:

- **Go** resolves modules from VCS tags, so a module at `packages/go` needs
  its module path to be `github.com/codernirdesh/digit-to-words-nepali/packages/go`
  and tags of the form `packages/go/vX.Y.Z` rather than `go-vX.Y.Z`. The publish
  step is just pushing that tag; `proxy.golang.org` picks it up.
- **PHP (Packagist)** reads `composer.json` from the repository root by
  default, so a subdirectory package needs a read-only split repository, or
  Packagist's support for subdirectory packages if available.
- **Dart (pub.dev)** supports automated publishing from GitHub Actions with
  OIDC and a tag pattern, so `dart-vX.Y.Z` fits the existing scheme.
- **Java (Maven Central)** requires signed artifacts. Keep the signing key in
  the publishing environment's secrets.
