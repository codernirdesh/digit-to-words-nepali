'use strict';
/**
 * Evaluates a shared fixture case (shared/specification.md §12) with the
 * TypeScript implementation. `lib` is the package's public API — `src` in
 * Jest, `dist` in scripts/verify-parity.mjs — so both use identical logic.
 */

/** Maps the library's error messages to the shared error codes. */
const ERROR_CODES = [
  ['Input must contain only valid digits', 'invalid_number'],
  ['Input exceeds maximum supported value', 'out_of_range'],
  ['Input must be a non-empty string', 'empty_input'],
  ['Input must contain only Nepali digits', 'invalid_nepali_digits'],
  ['Input must contain only digits (0-9)', 'invalid_ascii_digits'],
  ['Number exceeds maximum safe integer value', 'number_too_large'],
  ['Invalid custom mapping configuration', 'invalid_custom_mapping'],
];

function errorCode(error) {
  const message = error && error.message ? error.message : String(error);
  const found = ERROR_CODES.find(([prefix]) => message.startsWith(prefix));
  if (!found) throw new Error(`Unmapped error: ${message}`);
  return { error: found[1] };
}

function attempt(fn) {
  try {
    return fn();
  } catch (error) {
    return errorCode(error);
  }
}

function typedInput(testCase) {
  const { input } = testCase;
  switch (testCase.inputType || 'string') {
    case 'string':
      return input;
    case 'number':
      return Number(input);
    case 'integer':
      return BigInt(input);
    default:
      throw new Error(`Unknown inputType ${testCase.inputType}`);
  }
}

/**
 * Fixture `scales` keys are exponents. The library keys custom scales by the
 * JavaScript number value, so 5 becomes 100000 and 21 becomes 1e21.
 */
function toLibraryConfig(config) {
  if (!config) return {};
  const result = { ...config };
  if (config.scales) {
    result.scales = {};
    for (const [exponent, mapping] of Object.entries(config.scales)) {
      result.scales[Number(10n ** BigInt(exponent))] = mapping;
    }
  }
  return result;
}

function evaluateCase(lib, testCase) {
  const input = typedInput(testCase);
  switch (testCase.function || 'words') {
    case 'words': {
      const config = toLibraryConfig(testCase.config);
      return {
        ne: attempt(() => lib.digitToNepaliWords(input, config)),
        en: attempt(() => lib.digitToEnglishWords(input, config)),
      };
    }
    case 'englishToUnicodeNumber':
      return attempt(() => lib.englishToUnicodeNumber(input));
    case 'unicodeToEnglishDigits':
      return attempt(() => lib.unicodeToEnglishDigits(input));
    case 'unicodeToEnglishNumber':
      return attempt(() => String(lib.unicodeToEnglishNumber(input)));
    case 'isValidNumber':
      return lib.isValidNumber(input);
    default:
      throw new Error(`Unknown function ${testCase.function}`);
  }
}

/** True if `actual` satisfies `expected` (a words case may list only ne or en). */
function matchesExpected(expected, actual) {
  if (expected && typeof expected === 'object' && !('error' in expected)) {
    return Object.keys(expected).every((k) => JSON.stringify(expected[k]) === JSON.stringify(actual[k]));
  }
  return JSON.stringify(expected) === JSON.stringify(actual);
}

module.exports = { evaluateCase, matchesExpected, errorCode };
