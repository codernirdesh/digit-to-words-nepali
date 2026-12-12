/**
 * Runs the cross-language fixtures in shared/fixtures against the TypeScript
 * sources. The Rust crate runs the same files (packages/rust/tests/fixtures.rs).
 */
import * as fs from "fs";
import * as path from "path";
import * as lib from "../src";
import { evaluateCase, matchesExpected, FixtureCase } from "./support/evaluateCase";

const FIXTURES = path.resolve(__dirname, "../../../shared/fixtures");

const files = fs
  .readdirSync(FIXTURES)
  .filter((f) => f.endsWith(".json"))
  .sort();

describe("shared fixtures", () => {
  it("are present", () => {
    expect(files.length).toBeGreaterThan(0);
  });

  for (const file of files) {
    const { cases } = JSON.parse(fs.readFileSync(path.join(FIXTURES, file), "utf8")) as { cases: FixtureCase[] };

    describe(file, () => {
      it.each(cases.map((c) => [c.name, c] as const))("%s", (_name, testCase) => {
        const actual = evaluateCase(lib, testCase);
        if (!matchesExpected(testCase.expected, actual)) {
          // toEqual gives a readable diff of what differed.
          expect(actual).toEqual(testCase.expected);
        }
      });
    });
  }
});
