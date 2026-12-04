import { readFileSync } from "node:fs";
import { load } from "../../wasm/js/beams.js";
import { setEngine } from "../src/engine.ts";
import * as beams from "../src/functions.ts";

const modulePath = process.argv[2];
if (!modulePath) throw new Error("Usage: node --experimental-strip-types example.ts module.wasm");
setEngine(await load(readFileSync(modulePath)));

function show(formula: string, calculate: () => number | number[][]): void {
  let result: string;
  try {
    const value = calculate();
    result = (typeof value === "number" ? [[value]] : value)
      .map((row: number[]): string =>
        row.map((cell: number): string => cell.toPrecision(12)).join(", "),
      )
      .join("; ");
  } catch (error: unknown) {
    if (!(error instanceof Error) || !/^#(?:NUM|VALUE)!:/.test(error.message)) throw error;
    result = error.message;
  }
  console.log(`${formula} | ${result}`);
}

console.log("Formula | Result (spill rows separated by semicolons)");
show("=BEAMS.INFLUENCE_REACTION_A(6,2)", (): number => beams.influence_reaction_a(6, 2));
show("=BEAMS.INFLUENCE_DEFLECTION(6,3,2,200,4)", (): number =>
  beams.influence_deflection(6, 3, 2, 200, 4),
);
show("=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{2})", (): number[][] =>
  beams.moving_max_moment(6, [[10, 20]], [[2]]),
);
show("=BEAMS.SEARCH_EXTREMES({8,4,3},200,4,{4})", (): number[][] =>
  beams.search_extremes([[8, 4, 3]], 200, 4, [[4]]),
);
show("=BEAMS.CONTINUOUS_AT({6,10,0,0},0,3,200,4)", (): number[][] =>
  beams.continuous_at([[6, 10, 0, 0]], 0, 3, 200, 4),
);
show("=BEAMS.INFLUENCE_REACTION_A(0,0)", (): number => beams.influence_reaction_a(0, 0));
show("=BEAMS.MOVING_MAX_MOMENT(6,{10,20},{})", (): number[][] =>
  beams.moving_max_moment(6, [[10, 20]], [[]]),
);
