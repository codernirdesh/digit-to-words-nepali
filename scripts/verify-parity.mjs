#!/usr/bin/env node
// Differential test: runs the same inputs through the TypeScript and Rust
// implementations and fails on any difference.
//
//   node scripts/verify-parity.mjs [--cases 20000] [--seed 1]
//
// Inputs are every shared fixture plus deterministic pseudo-random cases
// (same seed, same cases). Requires a built TypeScript package
// (packages/typescript/dist) and a Rust toolchain.

import { execFileSync } from 'node:child_process';
import { mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync, existsSync } from 'node:fs';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';
import { isDeepStrictEqual } from 'node:util';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const require = createRequire(import.meta.url);

const arg = (name, fallback) => {
  const i = process.argv.indexOf(`--${name}`);
  return i === -1 ? fallback : Number(process.argv[i + 1]);
};
const COUNT = arg('cases', 20000);
let seed = arg('seed', 1) >>> 0;

const dist = join(ROOT, 'packages/typescript/dist/index.js');
if (!existsSync(dist)) {
  console.error('verify-parity: build the TypeScript package first (cd packages/typescript && npm run build)');
  process.exit(1);
}
const lib = require(dist);
const { evaluateCase } = require(join(ROOT, 'packages/typescript/tests/support/evaluateCase.js'));

// mulberry32: small, fast, deterministic.
function rand() {
  seed = (seed + 0x6d2b79f5) >>> 0;
  let t = seed;
  t = Math.imul(t ^ (t >>> 15), t | 1);
  t ^= t + Math.imul(t ^ (t >>> 7), t | 61);
  return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
}
const int = (n) => Math.floor(rand() * n);
const pick = (items) => items[int(items.length)];
const chance = (p) => rand() < p;
const digits = (n) => Array.from({ length: n }, () => int(10)).join('');

const WORDS = ['', ' ', 'X', 'रु.', 'Rupees', 'paisa', 'a  b', 'शून्य'];

function randomConfig() {
  if (chance(0.3)) return undefined;
  const config = {};
  if (chance(0.3)) config.lang = pick(['ne', 'en']);
  if (chance(0.4)) config.isCurrency = chance(0.5);
  if (chance(0.15)) config.currency = pick(WORDS);
  if (chance(0.2)) config.includeDecimal = chance(0.5);
  if (chance(0.15)) config.decimalSuffix = pick(WORDS);
  if (chance(0.15)) config.currencyDecimalSuffix = pick(WORDS);
  if (chance(0.3)) config.individualDecimalDigits = chance(0.5);
  if (chance(0.3)) config.padDecimalDigits = chance(0.5);
  if (chance(0.1)) {
    config.units = {};
    for (let i = int(3); i >= 0; i--) config.units[chance(0.95) ? int(100) : 100 + int(50)] = { en: pick(WORDS), ne: pick(WORDS) };
  }
  if (chance(0.1)) {
    config.scales = {};
    const exponents = [2, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23, 25, 27, 29, 31, 33, 35, 37, 39];
    for (let i = int(3); i >= 0; i--) config.scales[chance(0.95) ? pick(exponents) : pick([0, 1, 4, 6, 40, 41])] = { en: pick(WORDS), ne: pick(WORDS) };
  }
  return config;
}

function randomNumberText() {
  const lead = chance(0.1) ? '0'.repeat(int(4)) : '';
  let text = lead + (chance(0.05) ? '0' : String(1 + int(9)) + digits(int(chance(0.2) ? 42 : 20)));
  if (chance(0.5)) text += '.' + digits(1 + int(chance(0.1) ? 30 : 4));
  if (chance(0.1)) text += pick(['e', 'E']) + pick(['', '+', '-']) + String(int(chance(0.1) ? 1e9 : 46));
  if (chance(0.03)) text = pick(['+', '-', ' ', ' ']) + text;
  if (chance(0.03)) text += pick([' ', '.', 'x', '\n']);
  return text;
}

function randomFloatText() {
  const v = pick([
    () => rand() * 10 ** int(25),
    () => int(1e6) / 100,
    () => int(1e9) / 1000,
    () => -rand() * 100,
    () => rand() * 1e-5,
    () => pick([NaN, Infinity, -Infinity, -0, 0, Number.MAX_SAFE_INTEGER, Number.MAX_VALUE, 1e21, 1e20]),
  ])();
  return String(v);
}

function randomCase(i) {
  const kind = rand();
  if (kind < 0.55) return { name: `random ${i}`, input: randomNumberText(), config: randomConfig() };
  if (kind < 0.7) return { name: `random ${i}`, input: randomFloatText(), inputType: 'number', config: randomConfig() };
  if (kind < 0.78) {
    const n = (chance(0.1) ? '-' : '') + String(1 + int(9)) + digits(int(38));
    return { name: `random ${i}`, input: n, inputType: 'integer', config: randomConfig() };
  }
  const alphabet = ['0', '1', '9', '०', '५', '९', ' ', '.', 'e', '-', 'a', '॥'];
  const junk = Array.from({ length: int(25) }, () => pick(alphabet)).join('');
  const fn = pick(['englishToUnicodeNumber', 'unicodeToEnglishDigits', 'unicodeToEnglishNumber', 'isValidNumber']);
  // Native limits differ for unicodeToEnglishNumber (2^53 - 1 vs u64::MAX),
  // so keep those inputs short enough to be shared semantics.
  const input = fn === 'unicodeToEnglishNumber' ? junk.slice(0, 15) : junk;
  return { name: `random ${i}`, function: fn, input };
}

const cases = [];
for (const file of readdirSync(join(ROOT, 'shared/fixtures')).filter((f) => f.endsWith('.json')).sort()) {
  for (const c of JSON.parse(readFileSync(join(ROOT, 'shared/fixtures', file), 'utf8')).cases) {
    const { expected, note, ...rest } = c;
    cases.push(rest);
  }
}
for (let i = 0; i < COUNT; i++) {
  const c = randomCase(i);
  if (c.config === undefined) delete c.config;
  cases.push(c);
}

const dir = mkdtempSync(join(tmpdir(), 'parity-'));
let rust;
try {
  const file = join(dir, 'cases.json');
  writeFileSync(file, JSON.stringify(cases));
  const stdout = execFileSync('cargo', ['run', '--quiet', '--release', '--example', 'parity', '--', file], {
    cwd: join(ROOT, 'packages/rust'),
    encoding: 'utf8',
    maxBuffer: 1 << 30,
    stdio: ['ignore', 'pipe', 'inherit'],
  });
  rust = JSON.parse(stdout);
} finally {
  rmSync(dir, { recursive: true, force: true });
}

const mismatches = [];
cases.forEach((c, i) => {
  const ts = evaluateCase(lib, c);
  if (!isDeepStrictEqual(ts, rust[i])) mismatches.push({ case: c, typescript: ts, rust: rust[i] });
});

if (mismatches.length) {
  for (const m of mismatches.slice(0, 20)) console.error(JSON.stringify(m, null, 2));
  console.error(`\nverify-parity: ${mismatches.length} of ${cases.length} cases differ between TypeScript and Rust`);
  process.exit(1);
}
console.log(`verify-parity: TypeScript and Rust agree on all ${cases.length} cases (seed ${arg('seed', 1)})`);
