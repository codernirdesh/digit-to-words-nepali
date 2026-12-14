# Contributing

Thanks for helping! This is a monorepo with one package per language that
must produce identical output. Read [ARCHITECTURE.md](./ARCHITECTURE.md) for
the big picture.

## Prerequisites

- Node.js 18 or newer (repository scripts and the TypeScript package)
- Rust stable, plus 1.85 if you want to check the MSRV locally
  (`rustup toolchain install 1.85`)

## Workflow

1. Branch from `main` (`feat/…`, `fix/…`, `docs/…`). Branches are short-lived;
   there are no long-running language branches.
2. Make the change, with tests.
3. Run the checks below for every package you touched. If you changed
   `shared/` or `scripts/`, run all of them.
4. Open a pull request against `main`. Keep commits focused; we use
   [Conventional Commits](https://www.conventionalcommits.org/) with optional
   scopes: `fix(ts): …`, `feat(rust): …`, `docs: …`.

## Common tasks

### Changing a word, scale or default

Edit the JSON in `shared/mappings/`, never the generated code, then:

```sh
node scripts/generate-mappings.mjs     # rewrites TS regions and src/mappings.rs
node scripts/validate-shared.mjs
```

Commit the JSON and the regenerated files together. Changing a word changes
output, so it needs a changelog entry in **every** package and usually a
minor (or, for 1.x npm, possibly major) version bump.

### Changing conversion behaviour

1. Update `shared/specification.md`.
2. Add or adjust cases in `shared/fixtures/`. Every case needs a unique
   `name`; see specification §12 for the format.
3. Implement the change in **every** package.
4. Run the parity check.

Behaviour changes are never silent: document them in each affected
package's `CHANGELOG.md`.

### Package-specific changes

API ergonomics, performance and documentation that don't change output can
be made in one package alone.

## Checks

```sh
# Shared data and generated code
node scripts/generate-mappings.mjs --check
node scripts/validate-shared.mjs

# TypeScript
cd packages/typescript
npm ci
npm run typecheck
npm test
npm run build
npm pack --dry-run

# Rust
cd packages/rust
cargo fmt --all -- --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test --all-features
cargo doc --no-deps

# Cross-language (needs the TypeScript build)
node scripts/verify-parity.mjs            # add --cases 200000 --seed N to dig deeper
node scripts/verify-packages.mjs          # pack and use both packages from clean projects
```

## Releasing (maintainers)

Each package is released on its own:

1. Bump the version in `packages/typescript/package.json` (and the lockfile:
   `npm version <x.y.z> --no-git-tag-version`) or in
   `packages/rust/Cargo.toml`, and move the changelog's `Unreleased` entries
   under the new version.
2. Merge to `main` through a pull request.
3. Tag the merge commit and push the tag:
   - npm: `git tag npm-v1.0.3 && git push origin npm-v1.0.3`
   - crates.io: `git tag rust-v0.1.0 && git push origin rust-v0.1.0`
4. The publish workflow checks that the tag matches the manifest, re-runs the
   tests, waits for approval in the protected environment, and publishes.

Never move or delete a pushed release tag.

## Code style

- TypeScript: follow the existing style; strict compiler settings are enforced.
- Rust: `rustfmt` defaults and `clippy::pedantic`. No `unsafe` (forbidden),
  no runtime dependencies, and nothing that panics on user input.
- An `.editorconfig` covers whitespace basics.

## License

By contributing you agree that your contributions are licensed under the
[BSD-3-Clause License](./LICENSE).
