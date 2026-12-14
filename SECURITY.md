# Security Policy

## Supported versions

| Package | Supported |
| --- | --- |
| npm `digit-to-words-nepali` | latest 1.x release |
| crates.io `digit-to-words-nepali` | latest 0.x release (once published) |

## Reporting a vulnerability

Please **do not** open a public issue. Report it privately through
[GitHub Security Advisories](https://github.com/codernirdesh/digit-to-words-nepali/security/advisories/new),
or email mail@nirdeshpokhrel.com.np.

Include the affected package and version, a minimal reproduction, and the
impact you observed. You can expect an acknowledgement within 7 days. Fixes are
released as patch versions of each affected package and credited in the
changelog unless you prefer otherwise.

## Scope and design notes

These libraries convert untrusted strings, so resource exhaustion is in scope:

- Work and memory are bounded by the input's length. Scientific notation is
  never expanded without bound (`"1e999999999"` is rejected in constant time
  and memory), and integer parts longer than 41 significant digits are
  rejected without arbitrary-precision parsing.
- The Rust crate forbids `unsafe` code, has no runtime dependencies, keeps no
  global state, and returns errors instead of panicking.
- The npm package has no runtime dependencies. Its result cache is bounded
  (LRU, 1000 entries) and copies results in and out.

## Supply chain

- Releases are published only from tag-triggered GitHub Actions workflows that
  run in protected environments, using npm and crates.io trusted publishing
  (short-lived OIDC credentials). npm releases carry provenance attestations.
- Workflows default to read-only permissions, and pull requests cannot reach
  publishing jobs.
