import { ConverterConfig, CustomUnits, CustomScales, Language } from '../types/converterTypes';
import { SCALE_VALUES } from '../mappings/scaleMappings';

/**
 * Largest number the scale table can name: 99 of the top scale, plus every
 * smaller scale — currently 10^41 - 1 (उनान्सय अदन्त सिंघर ...).
 *
 * Derived from the scale table so the two cannot drift apart when a new scale
 * is added.
 */
export const MAX_SUPPORTED_INTEGER = SCALE_VALUES.ADANTA_SINGHAR * 100n - 1n;

const MAX_SUPPORTED_DIGITS = MAX_SUPPORTED_INTEGER.toString().length;
const MAX_SUPPORTED_DESCRIPTION = `10^${MAX_SUPPORTED_DIGITS} - 1`;

/**
 * Largest exponent shift {@link toPlainNumericString} expands literally.
 * Comfortably above both the 41 supported integer digits and the 3 decimal
 * digits that rounding reads, so clamping beyond it never changes a result.
 */
const MAX_EXPANSION = 64;

/**
 * Expands JavaScript exponential notation into a plain decimal string.
 *
 * `String(1e21)` yields `"1e+21"`, which `BigInt()` rejects. Numbers with a
 * magnitude at or above 1e21 (and below 1e-6) always stringify this way, so
 * every numeric input is normalized before it is parsed.
 *
 * The expansion is bounded so that a short input such as `"1e400000000"`
 * cannot allocate a huge string. Only two things about the result matter to
 * the converters — whether the integer part fits the scale table, and the
 * first three decimal digits — so once a shift exceeds
 * {@link MAX_EXPANSION} positions:
 * - an integer part is returned as `10^41`, the smallest out-of-range value
 *   (or `0` when every digit is zero);
 * - a fraction is returned as `0.000`, which rounds to zero just as the
 *   original would.
 * Shifts up to that bound expand exactly as before.
 *
 * Non-exponential input is returned trimmed and otherwise untouched.
 */
export function toPlainNumericString(value: number | string): string {
  const str = (typeof value === 'number' ? String(value) : value).trim();

  const match = /^([+-]?)(\d+)(?:\.(\d+))?[eE]([+-]?\d+)$/.exec(str);
  if (!match) return str;

  const [, sign, intDigits, fracDigits = '', exponentText] = match;
  const digits = intDigits + fracDigits;

  // Exponents beyond ±1e15 behave identically to ±1e15 (both are far outside
  // every bound below) and stay exact as JavaScript numbers.
  const exponentDigits = exponentText.replace(/^[+-]/, '').replace(/^0+(?=\d)/, '');
  const exponent = exponentDigits.length > 15
    ? (exponentText.startsWith('-') ? -1e15 : 1e15)
    : parseInt(exponentText, 10);
  const pointPosition = intDigits.length + exponent;

  let expanded: string;
  if (pointPosition <= 0) {
    expanded = -pointPosition > MAX_EXPANSION
      ? '0.000'
      : `0.${'0'.repeat(-pointPosition)}${digits}`;
  } else if (pointPosition >= digits.length) {
    const zeros = pointPosition - digits.length;
    if (zeros > MAX_EXPANSION) {
      // Any non-zero digit followed by this many zeros is out of range.
      expanded = /[1-9]/.test(digits) ? `1${'0'.repeat(MAX_SUPPORTED_DIGITS)}` : '0';
    } else {
      expanded = digits + '0'.repeat(zeros);
    }
  } else {
    expanded = `${digits.slice(0, pointPosition)}.${digits.slice(pointPosition)}`;
  }

  return sign === '-' ? `-${expanded}` : expanded;
}

/**
 * Checks if a value is a valid non-negative number, string, or bigint.
 * Handles decimals, special cases, and size validation.
 */
export function isValidNumber(num: number | string | bigint): boolean {
  try {
    if (typeof num === 'bigint') return num >= 0n;
    if (typeof num === 'number') {
      return !isNaN(num) && isFinite(num) && num >= 0;
    }
    if (typeof num !== 'string') return false;

    const str = toPlainNumericString(num);
    if (!str) return false;

    const [intPart, decPart, ...rest] = str.split('.');
    if (rest.length > 0) return false;
    if (!intPart || !/^\d+$/.test(intPart)) return false;
    if (decPart !== undefined && !/^\d+$/.test(decPart)) return false;
    return true;
  } catch {
    return false;
  }
}

/**
 * Throws if the integer part is larger than the scale table can name.
 */
export function assertWithinSupportedRange(integer: bigint): void {
  if (integer > MAX_SUPPORTED_INTEGER) {
    throw new Error(`Input exceeds maximum supported value (${MAX_SUPPORTED_DESCRIPTION})`);
  }
}

/**
 * Parses the integer digits, without handing an over-long string to `BigInt`
 * (whose parsing cost grows faster than linearly). Anything with more
 * significant digits than the supported maximum is out of range regardless of
 * its exact value, so it is returned as `10^41`.
 */
function parseIntegerPart(intPart: string): bigint {
  const firstSignificant = intPart.search(/[1-9]/);
  if (firstSignificant === -1) return 0n;
  if (intPart.length - firstSignificant > MAX_SUPPORTED_DIGITS) {
    return MAX_SUPPORTED_INTEGER + 1n;
  }
  return BigInt(intPart);
}

/**
 * Splits a number into integer and decimal parts with proper rounding.
 * Decimals are rounded half-up to 2 places using exact decimal arithmetic; a
 * decimal that rounds up to 1.00 carries into the integer part (e.g. 1.999 -> 2).
 */
export function splitNumber(num: number | string | bigint): {
  integer: bigint;
  decimal?: string;
  /**
   * How many decimal digits the caller actually wrote, capped at 2. Used to
   * decide whether a trailing zero in `decimal` is a real digit or padding.
   */
  decimalDigits?: number;
} {
  if (typeof num === 'bigint') return { integer: num };

  const str = toPlainNumericString(num);
  const [intPart, decPart] = str.split('.');
  const integer = parseIntegerPart(intPart);

  // If no decimal part, return only integer
  if (!decPart) return { integer };

  const decimalDigits = Math.min(decPart.length, 2);

  // Round half-up to 2 places with integer arithmetic. Half-up depends only on
  // the third digit, so the first three digits decide the result exactly.
  // (Floating point is not used: Math.round(0.145 * 100) is 14, not 15.)
  const firstThree = parseInt(decPart.padEnd(3, '0').slice(0, 3), 10);
  const rounded = Math.floor((firstThree + 5) / 10);

  // Handle edge case: if rounding up to 100, increment the integer
  if (rounded === 100) {
    return { integer: integer + 1n };
  }

  return {
    integer,
    decimal: rounded.toString().padStart(2, '0'),
    decimalDigits
  };
}

/**
 * Validates language mapping structure.
 */
function isValidLanguageMapping(mapping: unknown): mapping is Record<Language, string> {
  if (!mapping || typeof mapping !== 'object') return false;
  const candidate = mapping as Partial<Record<Language, unknown>>;
  return typeof candidate.en === 'string' && typeof candidate.ne === 'string';
}

/**
 * Validates custom units configuration.
 */
function isValidCustomUnits(units: unknown): units is CustomUnits {
  if (!units || typeof units !== 'object') return false;
  return Object.entries(units).every(([key, value]) => {
    const num = Number(key);
    return Number.isInteger(num) && num >= 0 && num <= 99 && isValidLanguageMapping(value);
  });
}

/**
 * Validates custom scales configuration.
 */
function isValidCustomScales(scales: unknown): scales is CustomScales {
  if (!scales || typeof scales !== 'object') return false;
  const validScales = Object.values(SCALE_VALUES).map(Number);
  return Object.entries(scales).every(([key, value]) => {
    const num = Number(key);
    return validScales.includes(num) && isValidLanguageMapping(value);
  });
}

/**
 * Validates the entire custom mappings configuration.
 */
export function validateCustomMappings(config: Required<ConverterConfig>): boolean {
  try {
    if (config.units && !isValidCustomUnits(config.units)) return false;
    if (config.scales && !isValidCustomScales(config.scales)) return false;
    return true;
  } catch {
    return false;
  }
}
