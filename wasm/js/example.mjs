import { readFileSync } from "node:fs";
import { BeamsError, load } from "./beams.js";

const m = await load(readFileSync(process.argv[2]));
const print = (label, result, digits = 15) => {
  const values = Object.values(result).flatMap((value) =>
    typeof value === "object" ? Object.values(value) : [value],
  );
  console.log(label, ...values.map((value) => value.toPrecision(digits)));
};

print("reactions", m.f64.reactions("simple_uniform", [6, 10]));
print("extremes", m.f64.extremes("simple_uniform", [6, 10], 210e6, 8.0e-5));
print("at", m.f64.at("simple_point", [6, 2, 10], 3, 210e6, 8.0e-5));
print("at_f32", m.f32.at("simple_point", [6, 2, 10], 3, 210e6, 8.0e-5), 6);
print("loaded extremes", m.f64.loadedExtremes(6, "fixed-fixed", [
  { kind: "point", a: 2, p: 10 },
  { kind: "distributed", a1: 0, a2: 6, w1: 4, w2: 4 },
], 210e6, 8.0e-5));
print("moving", m.f64.movingMaxMoment(10, [8, 32, 32], [14, 14]));
print("span ends", m.f64.continuousSpanEnds([
  { length: 4, w: 3, p: 0, a: 0 },
  { length: 4, w: 3, p: 0, a: 0 },
]));
try {
  m.f64.at("simple_point", [0, 2, 10], 1, 1, 1);
  throw new Error("Expected an invalid span to fail");
} catch (error) {
  if (!(error instanceof BeamsError)) throw error;
  console.log("error", error.status, error.code, error.input, error.reason);
}
