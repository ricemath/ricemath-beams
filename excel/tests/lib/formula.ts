import * as beams from "../../src/functions.ts";

type Cell = number | string | (number | string)[][];
type Call = (...args: Cell[]) => Cell;

function split(text: string): string[] {
  const parts: string[] = [];
  let depth = 0;
  let current = "";
  for (const ch of text) {
    if (ch === "{") depth++;
    if (ch === "}") depth--;
    if (ch === "," && depth === 0) {
      parts.push(current);
      current = "";
    } else current += ch;
  }
  if (current !== "") parts.push(current);
  return parts;
}

function argument(text: string): Cell {
  const t = text.trim();
  if (!t.startsWith("{")) return Number(t);
  const inner = t.slice(1, -1);
  return inner
    .split(";")
    .map((row: string): number[] =>
      row.trim() === "" ? [] : row.split(",").map((cell: string): number => Number(cell)),
    );
}

/** Evaluate a formula such as `=BEAMS.INFLUENCE_REACTION_A(6,2)` through the add-in functions. */
export function evaluate(formula: string): string {
  const match = /^=BEAMS\.([A-Z_]+)\((.*)\)$/.exec(formula);
  if (!match) throw new Error(`not a BEAMS formula: ${formula}`);
  const name = (match[1] ?? "").toLowerCase();
  const table = beams as unknown as Record<string, Call>;
  const call = table[name];
  if (!call) throw new Error(`unknown function: ${name}`);
  try {
    const value = call(...split(match[2] ?? "").map(argument));
    return (typeof value === "number" || typeof value === "string" ? [[value]] : value)
      .map((row: (number | string)[]): string =>
        row
          .map((cell: number | string): string =>
            typeof cell === "number" ? cell.toPrecision(12) : JSON.stringify(cell),
          )
          .join(", "),
      )
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    return error.message;
  }
}
