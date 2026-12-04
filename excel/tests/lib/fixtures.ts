import { readFileSync } from "node:fs";

const view = new DataView(new ArrayBuffer(8));

/** One `R` line of the results file, f64 and f32 alike; `values` is null when the field is `-`. */
export interface ResultRow {
  type: string;
  fn: string;
  what: string;
  caseNo: string;
  args: number[];
  status: number;
  values: number[] | null;
  input: string;
}

/** One row of a fixture file: the argument text and the expected text are split, not parsed. */
export interface FixtureRow {
  fn: string;
  what: string;
  caseNo: string;
  args: string;
  expected: string;
  scale: string;
  k: number;
}

/** Sixteen hex digits of `f64::to_bits` to a number; a `-` field is none and is never parsed. */
export function bitsToNumbers(field: string): number[] | null {
  if (field === "-") return null;
  return field.split(",").map((digits): number => {
    view.setBigUint64(0, BigInt(`0x${digits}`));
    return view.getFloat64(0);
  });
}

/** A number to its 16 hex digits. */
export function numberToBits(value: number): string {
  view.setFloat64(0, value);
  return view.getBigUint64(0).toString(16).padStart(16, "0");
}

/** The `R` lines of the results file, and the count of its `END` line. */
export function readResults(path: string): { rows: ResultRow[]; end: number } {
  const rows: ResultRow[] = [];
  let end = -1;
  for (const line of readFileSync(path, "utf8").split("\n")) {
    if (line.startsWith("END ")) end = Number(line.slice(4));
    if (!line.startsWith("R\t")) continue;
    const [, type = "", fn = "", what = "", caseNo = "", args = "-", status = "", values = "-"] =
      line.split("\t");
    const input = line.split("\t")[8] ?? "-";
    rows.push({
      type,
      fn,
      what,
      caseNo,
      args: bitsToNumbers(args) ?? [],
      status: Number(status),
      values: bitsToNumbers(values),
      input,
    });
  }
  return { rows, end };
}

/** The rows of a fixture file: lines that start with `#` and the column line are skipped. */
export function readFixture(path: string): FixtureRow[] {
  const lines = readFileSync(path, "utf8")
    .split("\n")
    .filter((line) => line !== "" && !line.startsWith("#"));
  return lines.slice(1).map((line): FixtureRow => {
    const [fn = "", what = "", caseNo = "", args = "", expected = "", scale = "", k = ""] =
      line.split("\t");
    return { fn, what, caseNo, args, expected, scale, k: Number(k) };
  });
}
