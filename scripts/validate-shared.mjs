#!/usr/bin/env node
// Validates shared/mappings/*.json and shared/fixtures/*.json against the
// JSON Schemas in shared/schema/, plus semantic rules a schema cannot express.
//
//   node scripts/validate-shared.mjs
//
// Implements the subset of JSON Schema 2020-12 used by this repository, so it
// needs nothing beyond Node.js >= 18.

import { existsSync, readFileSync, readdirSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const ROOT = join(dirname(fileURLToPath(import.meta.url)), '..');
const SHARED = join(ROOT, 'shared');
const errors = [];

const typeOf = (v) => (v === null ? 'null' : Array.isArray(v) ? 'array' : Number.isInteger(v) ? 'integer' : typeof v);

function validate(value, schema, root, path) {
  const problems = [];
  const report = (msg) => problems.push(`${path || '/'}: ${msg}`);

  if (schema.$ref) {
    const target = schema.$ref.replace(/^#\//, '').split('/').reduce((s, k) => s[k], root);
    return validate(value, target, root, path);
  }
  if (schema.oneOf) {
    const matches = schema.oneOf.filter((s) => validate(value, s, root, path).length === 0).length;
    if (matches !== 1) report(`must match exactly one schema in oneOf (matched ${matches})`);
    return problems;
  }
  if ('const' in schema && value !== schema.const) report(`must equal ${JSON.stringify(schema.const)}`);
  if (schema.enum && !schema.enum.includes(value)) report(`must be one of ${schema.enum.join(', ')}`);
  if (schema.type) {
    const t = typeOf(value);
    const ok = schema.type === t || (schema.type === 'number' && (t === 'integer' || t === 'number'));
    if (!ok) {
      report(`must be ${schema.type}, got ${t}`);
      return problems;
    }
  }
  if (typeof value === 'string') {
    if (schema.minLength !== undefined && [...value].length < schema.minLength) report(`must have at least ${schema.minLength} characters`);
    if (schema.pattern && !new RegExp(schema.pattern, 'u').test(value)) report(`must match ${schema.pattern}`);
  }
  if (typeof value === 'number') {
    if (schema.minimum !== undefined && value < schema.minimum) report(`must be >= ${schema.minimum}`);
    if (schema.maximum !== undefined && value > schema.maximum) report(`must be <= ${schema.maximum}`);
  }
  if (Array.isArray(value)) {
    if (schema.minItems !== undefined && value.length < schema.minItems) report(`must have >= ${schema.minItems} items`);
    if (schema.maxItems !== undefined && value.length > schema.maxItems) report(`must have <= ${schema.maxItems} items`);
    if (schema.items) value.forEach((v, i) => problems.push(...validate(v, schema.items, root, `${path}/${i}`)));
  }
  if (typeOf(value) === 'object') {
    const props = schema.properties || {};
    for (const key of schema.required || []) if (!(key in value)) report(`missing required property "${key}"`);
    if (schema.minProperties !== undefined && Object.keys(value).length < schema.minProperties) report(`must have >= ${schema.minProperties} properties`);
    for (const [key, v] of Object.entries(value)) {
      if (schema.propertyNames) problems.push(...validate(key, schema.propertyNames, root, `${path}/${key}(name)`));
      if (key in props) problems.push(...validate(v, props[key], root, `${path}/${key}`));
      else if (schema.additionalProperties === false) report(`unexpected property "${key}"`);
      else if (typeof schema.additionalProperties === 'object') problems.push(...validate(v, schema.additionalProperties, root, `${path}/${key}`));
    }
  }
  return problems;
}

function check(file, schemaFile) {
  const data = JSON.parse(readFileSync(file, 'utf8'));
  const schema = JSON.parse(readFileSync(join(SHARED, 'schema', schemaFile), 'utf8'));
  for (const p of validate(data, schema, schema, '')) errors.push(`${file.slice(ROOT.length + 1)} ${p}`);
  return data;
}

for (const name of ['numbers', 'scales', 'languages', 'digits', 'rules']) {
  check(join(SHARED, 'mappings', `${name}.json`), `${name}.schema.json`);
}

const scaleExponents = new Set(JSON.parse(readFileSync(join(SHARED, 'mappings/scales.json'), 'utf8')).scales.map((s) => String(s.exponent)));
const names = new Set();
let total = 0;

const fixtureDir = join(SHARED, 'fixtures');
for (const file of (existsSync(fixtureDir) ? readdirSync(fixtureDir) : []).filter((f) => f.endsWith('.json')).sort()) {
  const path = join(SHARED, 'fixtures', file);
  const data = check(path, 'fixtures.schema.json');
  for (const c of data.cases || []) {
    total++;
    const where = `shared/fixtures/${file} "${c.name}"`;
    if (names.has(c.name)) errors.push(`${where}: duplicate case name`);
    names.add(c.name);

    const fn = c.function || 'words';
    const exp = c.expected;
    const isErr = exp && typeof exp === 'object' && 'error' in exp;
    if (fn === 'words' && (typeof exp !== 'object' || isErr)) errors.push(`${where}: words cases need an { ne, en } expected object`);
    if (fn === 'isValidNumber' && typeof exp !== 'boolean') errors.push(`${where}: isValidNumber expects a boolean`);
    if (fn !== 'words' && fn !== 'isValidNumber' && typeof exp !== 'string' && !isErr) errors.push(`${where}: ${fn} expects a string or an error`);
    if (fn !== 'words' && c.config) errors.push(`${where}: config only applies to words cases`);
    if (fn === 'unicodeToEnglishNumber' && typeof exp === 'string' && BigInt(exp) > BigInt(Number.MAX_SAFE_INTEGER)) {
      errors.push(`${where}: shared unicodeToEnglishNumber fixtures must stay <= 2^53 - 1`);
    }

    const type = c.inputType || 'string';
    if (type === 'integer') {
      if (!/^-?\d+$/.test(c.input)) errors.push(`${where}: integer input must be an optional '-' and digits`);
      else if (BigInt(c.input) >= 2n ** 128n || BigInt(c.input) < -(2n ** 127n)) errors.push(`${where}: integer input must fit in 128 bits`);
    }
    if (type === 'number' && c.input.trim() !== c.input) errors.push(`${where}: number input must not have surrounding whitespace`);

    for (const key of Object.keys(c.config?.scales || {})) {
      if (!scaleExponents.has(key) && !isErrorEverywhere(exp, 'invalid_custom_mapping')) {
        errors.push(`${where}: scale exponent ${key} is not a known scale; expect invalid_custom_mapping`);
      }
    }
  }
}

function isErrorEverywhere(exp, code) {
  return Object.values(exp).every((v) => v && v.error === code);
}

if (errors.length) {
  console.error(errors.join('\n'));
  console.error(`\n${errors.length} problem(s) in shared data`);
  process.exit(1);
}
console.log(`shared data is valid (${total} fixture cases)`);
