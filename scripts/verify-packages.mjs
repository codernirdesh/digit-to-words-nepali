#!/usr/bin/env node
// Proves each package is independently distributable: packs it exactly as a
// registry would, checks the archive contents, and uses it from a fresh
// consumer project outside the monorepo, with no network access needed.
//
//   node scripts/verify-packages.mjs [typescript] [rust]
//
// Requires npm and cargo. With no arguments, checks both packages.

import { execFileSync } from 'node:child_process';
import { mkdtempSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const selected = process.argv.slice(2);
const want = (name) => selected.length === 0 || selected.includes(name);

const run = (cmd, args, cwd, extra = {}) =>
  execFileSync(cmd, args, { cwd, encoding: 'utf8', stdio: ['ignore', 'pipe', 'inherit'], ...extra });

function fail(message) {
  console.error(`verify-packages: ${message}`);
  process.exit(1);
}

function assertContents(label, files, required, forbidden) {
  for (const f of required) if (!files.includes(f)) fail(`${label} is missing ${f}`);
  for (const pattern of forbidden) {
    const hit = files.find((f) => pattern.test(f));
    if (hit) fail(`${label} must not contain ${hit}`);
  }
}

const work = mkdtempSync(join(tmpdir(), 'verify-packages-'));
try {
  if (want('typescript')) {
    const pkgDir = join(ROOT, 'packages/typescript');
    const pkg = JSON.parse(readFileSync(join(pkgDir, 'package.json'), 'utf8'));
    if (Object.keys(pkg.dependencies || {}).length) fail('the npm package must have no runtime dependencies');

    const [packed] = JSON.parse(run('npm', ['pack', '--json', '--pack-destination', work], pkgDir));
    const files = packed.files.map((f) => f.path);
    assertContents(
      'npm tarball',
      files,
      ['package.json', 'README.md', 'LICENSE', 'CHANGELOG.md', 'dist/index.js', 'dist/index.d.ts', 'src/index.ts', 'src/mappings/numberMappings.ts'],
      [/^tests\//, /^shared\//, /fixtures/, /node_modules/, /\.tgz$/, /tsconfig/, /jest\.config/],
    );

    const consumer = join(work, 'npm-consumer');
    mkdirSync(consumer);
    writeFileSync(join(consumer, 'package.json'), JSON.stringify({ name: 'consumer', version: '0.0.0', private: true }));
    run('npm', ['install', '--offline', '--no-audit', '--no-fund', join(work, packed.filename)], consumer);
    writeFileSync(
      join(consumer, 'smoke.js'),
      `const m = require('digit-to-words-nepali');
const assert = require('assert');
assert.strictEqual(m.digitToNepaliWords(1234), 'एक हजार दुई सय चौँतिस');
assert.strictEqual(m.digitToEnglishWords('1.5', { isCurrency: true }), 'Dollars one cents fifty');
assert.strictEqual(m.englishToUnicodeNumber(2081), '२०८१');
assert.strictEqual(m.MAX_SUPPORTED_INTEGER, 10n ** 41n - 1n);
console.log('npm consumer OK');
`,
    );
    process.stdout.write(run('node', ['smoke.js'], consumer));
    console.log(`npm tarball: ${packed.filename}, ${files.length} files, ${packed.size} bytes packed, ${packed.unpackedSize} unpacked`);
  }

  if (want('rust')) {
    const crateDir = join(ROOT, 'packages/rust');
    const target = join(work, 'cargo-target');
    const files = run('cargo', ['package', '--list', '--allow-dirty'], crateDir).trim().split('\n');
    assertContents(
      'crate',
      files,
      ['Cargo.toml', 'Cargo.toml.orig', 'README.md', 'LICENSE', 'CHANGELOG.md', 'src/lib.rs', 'src/mappings.rs'],
      [/^tests\/(fixtures|support)/, /fixtures/, /parity/, /shared\//, /^target\//],
    );
    // Builds the packaged sources in isolation, exactly as crates.io would.
    run('cargo', ['package', '--allow-dirty', '--target-dir', target], crateDir);
    const version = /^version\s*=\s*"([^"]+)"/m.exec(readFileSync(join(crateDir, 'Cargo.toml'), 'utf8'))[1];
    const unpacked = join(target, 'package', `digit-to-words-nepali-${version}`);
    const crateFile = readdirSync(join(target, 'package')).find((f) => f.endsWith('.crate'));

    const consumer = join(work, 'cargo-consumer');
    mkdirSync(join(consumer, 'src'), { recursive: true });
    writeFileSync(
      join(consumer, 'Cargo.toml'),
      `[package]\nname = "consumer"\nversion = "0.0.0"\nedition = "2024"\npublish = false\n\n[dependencies]\ndigit-to-words-nepali = { path = ${JSON.stringify(unpacked)} }\n\n[workspace]\n`,
    );
    writeFileSync(
      join(consumer, 'src/main.rs'),
      `use digit_to_words_nepali::{digit_to_nepali_words, english_to_unicode_number, ConverterConfig, MAX_SUPPORTED_INTEGER};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = ConverterConfig::default();
    assert_eq!(digit_to_nepali_words("1234", &config)?, "एक हजार दुई सय चौँतिस");
    assert!(digit_to_nepali_words(MAX_SUPPORTED_INTEGER, &config)?.starts_with("उनान्सय अदन्त सिंघर"));
    assert_eq!(english_to_unicode_number(2081)?, "२०८१");
    println!("cargo consumer OK");
    Ok(())
}
`,
    );
    process.stdout.write(run('cargo', ['run', '--quiet', '--offline', '--target-dir', target], consumer));
    console.log(`crate: ${crateFile}, ${files.length} files`);
  }
} finally {
  rmSync(work, { recursive: true, force: true });
}
