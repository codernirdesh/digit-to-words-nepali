#!/usr/bin/env node
// Generates native TypeScript and Rust constants from shared/mappings/*.json.
//
//   node scripts/generate-mappings.mjs          write generated code
//   node scripts/generate-mappings.mjs --check  fail if anything is stale
//
// Output is deterministic: the same JSON always produces byte-identical files.
// TypeScript files keep their hand-written code; only the regions between
// `// @generated-begin <name>` and `// @generated-end <name>` are replaced.
// The Rust file packages/rust/src/mappings.rs is generated in full.
//
// No dependencies beyond Node.js >= 18.

import { readFileSync, writeFileSync, existsSync } from 'node:fs';
import { dirname, join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const CHECK = process.argv.includes('--check');

const readJson = (rel) => JSON.parse(readFileSync(join(ROOT, rel), 'utf8'));

const numbers = readJson('shared/mappings/numbers.json').numbers;
const scales = readJson('shared/mappings/scales.json').scales;
const languages = readJson('shared/mappings/languages.json').languages;
const digits = readJson('shared/mappings/digits.json').digits;
const rules = readJson('shared/mappings/rules.json');

// ---------------------------------------------------------------------------
// Consistency checks: the JSON is the source of truth, so guard it.
// ---------------------------------------------------------------------------

function fail(message) {
  console.error(`generate-mappings: ${message}`);
  process.exit(1);
}

// Non-empty, trimmed, single ASCII spaces between parts. The Rust converter
// relies on this to emit built-in words without re-normalising whitespace.
const isWord = (s) => typeof s === 'string' && /^\S+( \S+)*$/.test(s);

if (numbers.length !== 100) fail(`numbers.json must have 100 entries, found ${numbers.length}`);
numbers.forEach((n, i) => {
  if (n.value !== i) fail(`numbers.json entry ${i} has value ${n.value}`);
  if (!isWord(n.en) || !isWord(n.ne)) fail(`numbers.json entry ${i} needs non-empty, trimmed, singly spaced en/ne`);
});

let previous = -1;
const keys = new Set();
for (const s of scales) {
  if (!/^[A-Z][A-Z_]*$/.test(s.key)) fail(`scale key ${s.key} must be UPPER_SNAKE_CASE`);
  if (keys.has(s.key)) fail(`duplicate scale key ${s.key}`);
  keys.add(s.key);
  if (!Number.isInteger(s.exponent) || s.exponent <= previous) fail(`scales must be ascending by exponent (${s.key})`);
  if (s.value !== '1' + '0'.repeat(s.exponent)) fail(`scale ${s.key} value must equal 10^${s.exponent}`);
  if (!isWord(s.en) || !isWord(s.ne)) fail(`scale ${s.key} needs non-empty, trimmed, singly spaced en/ne`);
  previous = s.exponent;
}
if (scales[0].exponent !== 2 || scales[1].exponent !== 3) fail('the two smallest scales must be 10^2 and 10^3');
for (let i = 2; i < scales.length; i++) {
  // Every scale above a thousand is a two-digit group (lakh, crore, ...).
  if (scales[i].exponent !== scales[i - 1].exponent + 2) fail(`scale ${scales[i].key} breaks the two-digit grouping`);
}
const top = scales[scales.length - 1];
const expectedMax = '9'.repeat(top.exponent + 2);
if (rules.maxSupportedInteger !== expectedMax) fail(`rules.maxSupportedInteger must be ${expectedMax}`);
if (rules.maxSupportedDigits !== expectedMax.length) fail(`rules.maxSupportedDigits must be ${expectedMax.length}`);

if (digits.length !== 10) fail('digits.json must have 10 entries');
digits.forEach((d, i) => {
  if (d.ascii !== String(i)) fail(`digits.json entry ${i} has ascii ${d.ascii}`);
  if ([...d.nepali].length !== 1 || d.nepali.codePointAt(0) !== 0x0966 + i) fail(`digits.json entry ${i} must be U+${(0x0966 + i).toString(16)}`);
});

for (const lang of ['ne', 'en']) {
  const l = languages[lang];
  if (!l) fail(`languages.json is missing ${lang}`);
  for (const k of ['currency', 'decimalSuffix', 'currencyDecimalSuffix']) {
    if (!isWord(l[k])) fail(`languages.${lang}.${k} must be non-empty, trimmed and singly spaced`);
  }
}

const errorCodes = rules.errors.map((e) => e.code);
for (const code of ['invalid_number', 'out_of_range', 'empty_input', 'invalid_nepali_digits', 'invalid_ascii_digits', 'number_too_large', 'invalid_custom_mapping']) {
  if (!errorCodes.includes(code)) fail(`rules.errors is missing ${code}`);
}

// ---------------------------------------------------------------------------
// TypeScript
// ---------------------------------------------------------------------------

const tsStr = (s) => `'${s.replace(/\\/g, '\\\\').replace(/'/g, "\\'")}'`;
const descending = [...scales].reverse();

const tsRegions = {
  'packages/typescript/src/mappings/numberMappings.ts': {
    numbers: numbers
      .map((n, i) => `  [${n.value}, { en: ${tsStr(n.en)}, ne: ${tsStr(n.ne)} }]${i < numbers.length - 1 ? ',' : ''}`)
      .join('\n'),
  },
  'packages/typescript/src/mappings/scaleMappings.ts': {
    'scale-values': descending.map((s) => `  ${s.key}: 10n ** ${s.exponent}n,`).join('\n'),
    'scale-mappings': descending
      .map((s, i) => `  { value: SCALE_VALUES.${s.key}, names: { en: ${tsStr(s.en)}, ne: ${tsStr(s.ne)} } }${i < descending.length - 1 ? ',' : ''}`)
      .join('\n'),
  },
  'packages/typescript/src/utils/configUtils.ts': {
    'language-defaults': ['ne', 'en']
      .map((lang, i) => {
        const l = languages[lang];
        return [
          `  ${lang}: {`,
          `    currency: ${tsStr(l.currency)},`,
          `    decimalSuffix: ${tsStr(l.decimalSuffix)},`,
          `    currencyDecimalSuffix: ${tsStr(l.currencyDecimalSuffix)}`,
          `  }${i === 0 ? ',' : ''}`,
        ].join('\n');
      })
      .join('\n'),
  },
  'packages/typescript/src/utils/numberUtils.ts': {
    digits: [
      '  ' + digits.slice(0, 5).map((d) => `'${d.ascii}': ${tsStr(d.nepali)}`).join(', ') + ',',
      '  ' + digits.slice(5).map((d) => `'${d.ascii}': ${tsStr(d.nepali)}`).join(', '),
    ].join('\n'),
  },
};

const BEGIN_NOTE = ' — from shared/mappings; edit there and run `node scripts/generate-mappings.mjs`';

function replaceRegions(source, regions, file) {
  let out = source;
  for (const [name, body] of Object.entries(regions)) {
    const re = new RegExp(`(  // @generated-begin ${name}[^\\n]*\\n)([\\s\\S]*?)(  // @generated-end ${name}\\n)`);
    if (!re.test(out)) fail(`${file} is missing the @generated region "${name}"`);
    out = out.replace(re, () => `  // @generated-begin ${name}${BEGIN_NOTE}\n${body}\n  // @generated-end ${name}\n`);
  }
  return out;
}

// ---------------------------------------------------------------------------
// Rust
// ---------------------------------------------------------------------------

const rsStr = (s) => JSON.stringify(s); // JSON escapes are valid Rust escapes for these strings
const variant = (key) => key.toLowerCase().replace(/(^|_)([a-z])/g, (_, __, c) => c.toUpperCase());
const sup = (n) => String(n).replace(/\d/g, (d) => '⁰¹²³⁴⁵⁶⁷⁸⁹'[d]);
const msg = (code) => rules.errors.find((e) => e.code === code).message;

function rust() {
  const lines = [];
  const p = (s = '') => lines.push(s);
  p('// @generated by scripts/generate-mappings.mjs from shared/mappings/*.json.');
  p('// Do not edit by hand: change the JSON and run `node scripts/generate-mappings.mjs`.');
  p();
  p('//! Static word tables, scales, language defaults and limits.');
  p();
  p('/// English and Nepali spellings of a built-in word.');
  p('#[derive(Debug, Clone, Copy, PartialEq, Eq)]');
  p('pub(crate) struct Words {');
  p('    pub(crate) en: &\'static str,');
  p('    pub(crate) ne: &\'static str,');
  p('}');
  p();
  p('/// Words for 0 to 99, indexed by value.');
  p('pub(crate) const NUMBER_WORDS: [Words; 100] = [');
  for (const n of numbers) p(`    Words { en: ${rsStr(n.en)}, ne: ${rsStr(n.ne)} },`);
  p('];');
  p();
  p('/// A named power of ten in the South Asian numbering system.');
  p('///');
  p('/// Scales are identified by this enum rather than by numeric value, so a');
  p('/// custom scale word can never be attached to a value the converter does not');
  p('/// use. Variants are ordered from smallest to largest.');
  p('#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]');
  p('pub enum Scale {');
  for (const s of scales) {
    p(`    /// 10${sup(s.exponent)}: ${s.en} / ${s.ne}`);
    p(`    ${variant(s.key)},`);
  }
  p('}');
  p();
  p('impl Scale {');
  p('    /// Every scale, smallest first.');
  p(`    pub const ALL: [Scale; ${scales.length}] = [`);
  for (const s of scales) p(`        Scale::${variant(s.key)},`);
  p('    ];');
  p();
  p('    /// The power of ten this scale names, e.g. `5` for a lakh.');
  p('    #[must_use]');
  p('    pub const fn exponent(self) -> u32 {');
  p('        match self {');
  for (const s of scales) p(`            Scale::${variant(s.key)} => ${s.exponent},`);
  p('        }');
  p('    }');
  p();
  p('    /// The exact value of this scale as a decimal string, e.g. `"100000"`.');
  p('    #[must_use]');
  p('    pub const fn value(self) -> &\'static str {');
  p('        match self {');
  for (const s of scales) p(`            Scale::${variant(s.key)} => ${rsStr(s.value)},`);
  p('        }');
  p('    }');
  p();
  p('    pub(crate) const fn words(self) -> Words {');
  p('        match self {');
  for (const s of scales) p(`            Scale::${variant(s.key)} => Words { en: ${rsStr(s.en)}, ne: ${rsStr(s.ne)} },`);
  p('        }');
  p('    }');
  p('}');
  p();
  p('/// Nepali (Devanagari) digits, indexed by ASCII digit value.');
  p(`pub(crate) const NEPALI_DIGITS: [char; 10] = [${digits.map((d) => `'${d.nepali}'`).join(', ')}];`);
  p();
  for (const lang of ['ne', 'en']) {
    const l = languages[lang];
    p(`pub(crate) const DEFAULT_CURRENCY_${lang.toUpperCase()}: &str = ${rsStr(l.currency)};`);
    p(`pub(crate) const DEFAULT_DECIMAL_SUFFIX_${lang.toUpperCase()}: &str = ${rsStr(l.decimalSuffix)};`);
    p(`pub(crate) const DEFAULT_CURRENCY_DECIMAL_SUFFIX_${lang.toUpperCase()}: &str = ${rsStr(l.currencyDecimalSuffix)};`);
  }
  p();
  p('/// The largest integer that can be converted: 10⁴¹ − 1, as an exact string.');
  p('///');
  p('/// ```');
  p('/// assert_eq!(digit_to_words_nepali::MAX_SUPPORTED_INTEGER.len(), 41);');
  p('/// ```');
  p(`pub const MAX_SUPPORTED_INTEGER: &str = ${rsStr(rules.maxSupportedInteger)};`);
  p();
  p('/// Number of digits in [`MAX_SUPPORTED_INTEGER`].');
  p(`pub const MAX_SUPPORTED_DIGITS: usize = ${rules.maxSupportedDigits};`);
  p();
  for (const e of rules.errors) {
    p(`pub(crate) const MSG_${e.code.toUpperCase()}: &str = ${rsStr(e.message)};`);
  }
  return lines.join('\n') + '\n';
}

// ---------------------------------------------------------------------------
// Write or check
// ---------------------------------------------------------------------------

const outputs = new Map();
for (const [file, regions] of Object.entries(tsRegions)) {
  const path = join(ROOT, file);
  outputs.set(path, replaceRegions(readFileSync(path, 'utf8'), regions, file));
}
outputs.set(join(ROOT, 'packages/rust/src/mappings.rs'), rust());

// The TypeScript error messages are hand-written; make sure they still match
// the canonical messages so error categories stay comparable across packages.
const tsSources = ['converters/baseConverter.ts', 'utils/validationUtils.ts', 'utils/numberUtils.ts']
  .map((f) => readFileSync(join(ROOT, 'packages/typescript/src', f), 'utf8'))
  .join('\n');
for (const code of ['invalid_number', 'empty_input', 'invalid_nepali_digits', 'invalid_ascii_digits', 'number_too_large', 'invalid_custom_mapping']) {
  if (!tsSources.includes(msg(code))) fail(`TypeScript sources no longer contain the canonical "${code}" message: ${msg(code)}`);
}

let stale = 0;
for (const [path, content] of outputs) {
  const current = existsSync(path) ? readFileSync(path, 'utf8') : null;
  if (current === content) continue;
  if (CHECK) {
    console.error(`stale: ${relative(ROOT, path)}`);
    stale++;
  } else {
    writeFileSync(path, content);
    console.log(`wrote ${relative(ROOT, path)}`);
  }
}

if (CHECK && stale > 0) {
  fail(`${stale} generated file(s) are out of date; run \`node scripts/generate-mappings.mjs\` and commit the result`);
}
if (CHECK) console.log('generated mappings are up to date');
