export type CaseResult = string | boolean | { error: string } | { ne?: unknown; en?: unknown };

export interface FixtureCase {
  name: string;
  function?: string;
  input: string;
  inputType?: 'string' | 'number' | 'integer';
  config?: Record<string, unknown>;
  expected: CaseResult;
  note?: string;
}

export function evaluateCase(lib: unknown, testCase: FixtureCase): CaseResult;
export function matchesExpected(expected: CaseResult, actual: CaseResult): boolean;
export function errorCode(error: unknown): { error: string };
