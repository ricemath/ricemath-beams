import { call, engine } from "./engine.ts";
import type {
  UncertainResult,
  LoadSpec,
  NodeSupport,
  SpanLoad,
  StiffnessSpan,
} from "../../wasm/js/beams.js";

/**
 * Influence of a unit downward force on the upward reaction at support A.
 * @customfunction INFLUENCE_REACTION_A
 * @param span Span length, finite and greater than zero, in consistent length units.
 * @param load_x Load position from A, finite and in [0, span], in length units.
 * @returns Reaction per unit force (dimensionless).
 */
export function influence_reaction_a(span: number, load_x: number): number {
  return call(() => engine().f64.influenceReactionA(span, load_x));
}

/**
 * Influence of a unit downward force on the upward reaction at support B.
 * @customfunction INFLUENCE_REACTION_B
 * @param span Span length, finite and greater than zero, in consistent length units.
 * @param load_x Load position from A, finite and in [0, span], in length units.
 * @returns Reaction per unit force (dimensionless).
 */
export function influence_reaction_b(span: number, load_x: number): number {
  return call(() => engine().f64.influenceReactionB(span, load_x));
}

/**
 * Shear influence of a unit downward force, using the right side at the load.
 * @customfunction INFLUENCE_SHEAR
 * @param span Span length, finite and greater than zero, in consistent length units.
 * @param section Section position from A, finite and in [0, span], in length units.
 * @param load_x Load position from A, finite and in [0, span], in length units.
 * @returns Shear per unit force (dimensionless).
 */
export function influence_shear(span: number, section: number, load_x: number): number {
  return call(() => engine().f64.influenceShear(span, section, load_x));
}

/**
 * Sagging moment influence of a unit downward force at a section.
 * @customfunction INFLUENCE_MOMENT
 * @param span Span length, finite and greater than zero, in consistent length units.
 * @param section Section position from A, finite and in [0, span], in length units.
 * @param load_x Load position from A, finite and in [0, span], in length units.
 * @returns Moment per unit force, in length units.
 */
export function influence_moment(span: number, section: number, load_x: number): number {
  return call(() => engine().f64.influenceMoment(span, section, load_x));
}

type Range = number[][];

/** Read a range row by row as a list of numbers. */
function cells(range: Range, name: string): number[] {
  const list = range.flat();
  for (const cell of list) {
    if (typeof cell !== "number") throw new TypeError(`${name} must hold numbers only`);
  }
  return list;
}

/** Read a range of spans: one row of length, w, p, a for each span. */
function toSpans(range: Range): SpanLoad[] {
  return range.map((row) => {
    const [length = NaN, w = NaN, p = NaN, a = NaN] = cells([row], "spans");
    return { length, w, p, a };
  });
}

/** Turn a number into an index of a frozen table of the wrapper; the number is checked first. */
function tableName(table: readonly string[], value: number, name: string): string {
  const found = Number.isInteger(value) ? table[value] : undefined;
  if (found === undefined) throw new RangeError(`${name} must be a whole number of the table`);
  return found;
}

/**
 * Deflection influence of a unit downward force at a section.
 * @customfunction INFLUENCE_DEFLECTION
 * @param span Span length, finite and greater than zero, in length units.
 * @param section Section position from A, finite and in [0, span], in length units.
 * @param load_x Load position from A, finite and in [0, span], in length units.
 * @param e Modulus of elasticity, finite and greater than zero, in force per area.
 * @param i Second moment of area, finite and greater than zero, in length to the fourth.
 * @returns Deflection per unit force, in length per force.
 */
export function influence_deflection(
  span: number,
  section: number,
  load_x: number,
  e: number,
  i: number,
): number {
  return call(() => engine().f64.influenceDeflection(span, section, load_x, e, i));
}

/**
 * Slope influence of a unit downward force at a section.
 * @customfunction INFLUENCE_SLOPE
 * @param span Span length, finite and greater than zero, in length units.
 * @param section Section position from A, finite and in [0, span], in length units.
 * @param load_x Load position from A, finite and in [0, span], in length units.
 * @param e Modulus of elasticity, finite and greater than zero, in force per area.
 * @param i Second moment of area, finite and greater than zero, in length to the fourth.
 * @returns Slope per unit force, in radians per force.
 */
export function influence_slope(
  span: number,
  section: number,
  load_x: number,
  e: number,
  i: number,
): number {
  return call(() => engine().f64.influenceSlope(span, section, load_x, e, i));
}

/**
 * Largest bending moment at a section for a train of axles on a simple span.
 * @customfunction MOVING_MAX_MOMENT_AT
 * @param span Span length, finite and greater than zero, in length units.
 * @param section Section position from A, finite and in [0, span], in length units.
 * @param axles Axle forces, a range read row by row, in force units.
 * @param spacings Distances between axles, a range read row by row, in length units.
 * @returns One row: moment (force times length), section and front axle position (length units).
 */
export function moving_max_moment_at(
  span: number,
  section: number,
  axles: Range,
  spacings: Range,
): number[][] {
  const r = call(() =>
    engine().f64.movingMaxMomentAt(
      span,
      section,
      cells(axles, "axles"),
      cells(spacings, "spacings"),
    ),
  );
  return [[r.value, r.section, r.front]];
}

/**
 * Largest bending moment anywhere for a train of axles on a simple span.
 * @customfunction MOVING_MAX_MOMENT
 * @param span Span length, finite and greater than zero, in length units.
 * @param axles Axle forces, a range read row by row, in force units.
 * @param spacings Distances between axles, a range read row by row, in length units.
 * @returns One row: moment (force times length), section and front axle position (length units).
 */
export function moving_max_moment(span: number, axles: Range, spacings: Range): number[][] {
  const r = call(() =>
    engine().f64.movingMaxMoment(span, cells(axles, "axles"), cells(spacings, "spacings")),
  );
  return [[r.value, r.section, r.front]];
}

/**
 * Largest moment and deflection of a beam type, with the positions of its couples.
 * @customfunction SEARCH_EXTREMES
 * @param beam One row: the beam type number (index of the wrapper's kinds), then its values.
 * @param e Modulus of elasticity, finite and greater than zero, in force per area.
 * @param i Second moment of area, finite and greater than zero, in length to the fourth.
 * @param couples Positions of couples from A, a range, each in [0, length], in length units.
 * @returns One row: moment, its position, deflection, its position (force times length, length).
 */
export function search_extremes(beam: Range, e: number, i: number, couples: Range): number[][] {
  const [kind = NaN, ...values] = cells(beam, "beam");
  const name = tableName(engine().kinds, kind, "beam");
  const r = call(() => engine().f64.searchExtremes(name, values, e, i, cells(couples, "couples")));
  return [[r.moment.value, r.moment.x, r.deflection.value, r.deflection.x]];
}

/**
 * End moments and end shears of each span of a continuous beam.
 * @customfunction CONTINUOUS_SPAN_ENDS
 * @param spans Range with one row for each span: length, w, p, a; 1 to 16 spans.
 * @returns One row for each span: moment left, moment right, shear left, shear right.
 */
export function continuous_span_ends(spans: Range): number[][] {
  const ends = call(() => engine().f64.continuousSpanEnds(toSpans(spans)));
  return ends.map((v) => [v.momentLeft, v.momentRight, v.shearLeft, v.shearRight]);
}

/**
 * Shear, moment, slope and deflection at a place of one span of a continuous beam.
 * @customfunction CONTINUOUS_AT
 * @param spans Range with one row for each span: length, w, p, a; 1 to 16 spans.
 * @param span Span index counted from zero, a whole number.
 * @param x Position from the left end of the span, in [0, length], in length units.
 * @param e Modulus of elasticity, finite and greater than zero, in force per area.
 * @param i Second moment of area, finite and greater than zero, in length to the fourth.
 * @returns One row: shear, moment, slope, deflection.
 */
export function continuous_at(
  spans: Range,
  span: number,
  x: number,
  e: number,
  i: number,
): number[][] {
  const r = call(() => engine().f64.continuousAt(toSpans(spans), span, x, e, i));
  return [[r.shear, r.moment, r.slope, r.deflection]];
}

/**
 * Largest moment and deflection of each span of a continuous beam.
 * @customfunction CONTINUOUS_EXTREMES
 * @param spans Range with one row for each span: length, w, p, a; 1 to 16 spans.
 * @param e Modulus of elasticity, finite and greater than zero, in force per area.
 * @param i Second moment of area, finite and greater than zero, in length to the fourth.
 * @returns One row for each span: moment, its local x, deflection, its local x.
 */
export function continuous_extremes(spans: Range, e: number, i: number): number[][] {
  const all = call(() => engine().f64.continuousExtremes(toSpans(spans), e, i));
  return all.map((v) => [v.moment.value, v.moment.x, v.deflection.value, v.deflection.x]);
}

const supportNames = ["simple-simple", "fixed-free", "fixed-fixed", "fixed-simple"] as const;

/** Read the loads of one span: one row for each load, kind (0 point, 1 couple, 2 distributed) then its values. */
function toLoads(loads: Range): LoadSpec[] {
  return loads.map((row) => {
    const [kind = NaN, a = NaN, b = NaN, c = NaN, d = NaN] = cells([row], "loads");
    const name = tableName(["point", "couple", "distributed"], kind, "load kind");
    if (name === "point") return { kind: "point", a, p: b };
    if (name === "couple") return { kind: "couple", a, m: b };
    return { kind: "distributed", a1: a, a2: b, w1: c, w2: d };
  });
}

/**
 * Support forces and end moments of one beam with several loads.
 * @customfunction LOADED_REACTIONS
 * @param length Span length, finite and greater than zero, in length units.
 * @param supports Support code: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple (fixed end at the left).
 * @param loads Range with one row for each load: kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1, w2.
 * @returns One row: force A, force B, moment A, moment B (force, force times length).
 */
export function loaded_reactions(length: number, supports: number, loads: Range): number[][] {
  const name = tableName(supportNames, supports, "supports") as (typeof supportNames)[number];
  const r = call(() => engine().f64.loadedReactions(length, name, toLoads(loads)));
  return [[r.forceA, r.forceB, r.momentA, r.momentB]];
}

/**
 * Shear, moment, slope and deflection at a place of one beam with several loads.
 * @customfunction LOADED_AT
 * @param length Span length, finite and greater than zero, in length units.
 * @param supports Support code: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple (fixed end at the left).
 * @param loads Range with one row for each load: kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1, w2.
 * @param x Position from the left end, in [0, length], in length units.
 * @param e Modulus of elasticity, finite and greater than zero, in force per area.
 * @param i Second moment of area, finite and greater than zero, in length to the fourth.
 * @returns One row: shear, moment, slope, deflection.
 */
export function loaded_at(
  length: number,
  supports: number,
  loads: Range,
  x: number,
  e: number,
  i: number,
): number[][] {
  const name = tableName(supportNames, supports, "supports") as (typeof supportNames)[number];
  const r = call(() => engine().f64.loadedAt(length, name, toLoads(loads), x, e, i));
  return [[r.shear, r.moment, r.slope, r.deflection]];
}

/**
 * Largest moment and deflection of one beam with several loads.
 * @customfunction LOADED_EXTREMES
 * @param length Span length, finite and greater than zero, in length units.
 * @param supports Support code: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple (fixed end at the left).
 * @param loads Range with one row for each load: kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1, w2.
 * @param e Modulus of elasticity, finite and greater than zero, in force per area.
 * @param i Second moment of area, finite and greater than zero, in length to the fourth.
 * @returns One row: moment, its position, deflection, its position (force times length, length).
 */
export function loaded_extremes(
  length: number,
  supports: number,
  loads: Range,
  e: number,
  i: number,
): number[][] {
  const name = tableName(supportNames, supports, "supports") as (typeof supportNames)[number];
  const r = call(() => engine().f64.loadedExtremes(length, name, toLoads(loads), e, i));
  return [[r.moment.value, r.moment.x, r.deflection.value, r.deflection.x]];
}

/** Build the spans of the stiffness method from a range of length, e, i and a range of load rows. */
function toStiffness(spans: Range, loads: Range): StiffnessSpan[] {
  const rows = spans.map((row) => {
    const [length = NaN, e = NaN, i = NaN] = cells([row], "spans");
    return { length, e, i, loads: [] as LoadSpec[] };
  });
  for (const row of loads) {
    const [index = NaN, kind = NaN, a = NaN, b = NaN, c = NaN, d = NaN] = cells([row], "loads");
    const span = Number.isInteger(index) ? rows[index] : undefined;
    if (span === undefined) throw new RangeError("loads: span index is not a span of the range");
    const name = tableName(["point", "couple", "distributed"], kind, "load kind");
    if (name === "point") span.loads.push({ kind: "point", a, p: b });
    else if (name === "couple") span.loads.push({ kind: "couple", a, m: b });
    else span.loads.push({ kind: "distributed", a1: a, a2: b, w1: c, w2: d });
  }
  return rows;
}

const nodeCodes = ["free", "pinned", "fixed"] as const;
const toSupports = (supports: Range): NodeSupport[] =>
  cells(supports, "supports").map((v) => tableName(nodeCodes, v, "support") as NodeSupport);

/**
 * End forces, end moments, deflections and slopes of each span of a continuous beam by the stiffness method.
 * @customfunction STIFFNESS_SOLVE
 * @param spans Range with one row for each span: length, e, i; 1 to 16 spans.
 * @param supports Node codes, a range read row by row, one more than spans: 0 free, 1 pinned, 2 fixed.
 * @param loads Range with one row for each load: span index from zero, kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1, w2.
 * @returns One row for each span: force A, force B, moment A, moment B, deflection A, slope A, deflection B, slope B.
 */
export function stiffness_solve(spans: Range, supports: Range, loads: Range): number[][] {
  const rows = toStiffness(spans, loads);
  const all = call(() => engine().stiffness.f64.stiffnessSolve(rows, toSupports(supports)));
  return all.map((v) => [
    v.ends.forceA,
    v.ends.forceB,
    v.ends.momentA,
    v.ends.momentB,
    v.deflectionA,
    v.slopeA,
    v.deflectionB,
    v.slopeB,
  ]);
}

/**
 * Shear, moment, slope and deflection at a place of one span of a continuous beam by the stiffness method.
 * @customfunction STIFFNESS_AT
 * @param spans Range with one row for each span: length, e, i; 1 to 16 spans.
 * @param supports Node codes, a range read row by row, one more than spans: 0 free, 1 pinned, 2 fixed.
 * @param loads Range with one row for each load: span index from zero, kind (0 point, 1 couple, 2 distributed), then a and p; a and m; or a1, a2, w1, w2.
 * @param span Span index counted from zero, a whole number.
 * @param x Position from the left end of the span, in [0, length], in length units.
 * @returns One row: shear, moment, slope, deflection.
 */
export function stiffness_at(
  spans: Range,
  supports: Range,
  loads: Range,
  span: number,
  x: number,
): number[][] {
  const rows = toStiffness(spans, loads);
  const r = call(() => engine().stiffness.f64.stiffnessAt(rows, toSupports(supports), span, x));
  return [[r.shear, r.moment, r.slope, r.deflection]];
}

/** Present a scalar uncertain result as Excel cells, including every warning. */
function uncertainRow(result: UncertainResult): (number | string)[][] {
  return [[result.value, result.stdDev, result.warnings.join("; ")]];
}

/**
 * Influence value, standard deviation and warning in three cells.
 * @customfunction INFLUENCE_REACTION_A_U
 * @param span Nominal span in the units of the plain function.
 * @param load_x Nominal load_x in the units of the plain function.
 * @param std_span Standard deviation of span; an empty cell means zero.
 * @param std_load_x Standard deviation of load_x; an empty cell means zero.
 * @returns One row: value, standard deviation, note.
 */
export function influence_reaction_a_u(
  span: number,
  load_x: number,
  std_span: number | null,
  std_load_x: number | null,
): (number | string)[][] {
  return uncertainRow(
    call(() =>
      engine().f64.influenceReactionA(
        { value: span, stdDev: std_span ?? 0 },
        { value: load_x, stdDev: std_load_x ?? 0 },
      ),
    ),
  );
}

/**
 * Influence value, standard deviation and warning in three cells.
 * @customfunction INFLUENCE_REACTION_B_U
 * @param span Nominal span in the units of the plain function.
 * @param load_x Nominal load_x in the units of the plain function.
 * @param std_span Standard deviation of span; an empty cell means zero.
 * @param std_load_x Standard deviation of load_x; an empty cell means zero.
 * @returns One row: value, standard deviation, note.
 */
export function influence_reaction_b_u(
  span: number,
  load_x: number,
  std_span: number | null,
  std_load_x: number | null,
): (number | string)[][] {
  return uncertainRow(
    call(() =>
      engine().f64.influenceReactionB(
        { value: span, stdDev: std_span ?? 0 },
        { value: load_x, stdDev: std_load_x ?? 0 },
      ),
    ),
  );
}

/**
 * Influence value, standard deviation and warning in three cells.
 * @customfunction INFLUENCE_SHEAR_U
 * @param span Nominal span in the units of the plain function.
 * @param section Nominal section in the units of the plain function.
 * @param load_x Nominal load_x in the units of the plain function.
 * @param std_span Standard deviation of span; an empty cell means zero.
 * @param std_section Standard deviation of section; an empty cell means zero.
 * @param std_load_x Standard deviation of load_x; an empty cell means zero.
 * @returns One row: value, standard deviation, note.
 */
export function influence_shear_u(
  span: number,
  section: number,
  load_x: number,
  std_span: number | null,
  std_section: number | null,
  std_load_x: number | null,
): (number | string)[][] {
  return uncertainRow(
    call(() =>
      engine().f64.influenceShear(
        { value: span, stdDev: std_span ?? 0 },
        { value: section, stdDev: std_section ?? 0 },
        { value: load_x, stdDev: std_load_x ?? 0 },
      ),
    ),
  );
}

/**
 * Influence value, standard deviation and warning in three cells.
 * @customfunction INFLUENCE_MOMENT_U
 * @param span Nominal span in the units of the plain function.
 * @param section Nominal section in the units of the plain function.
 * @param load_x Nominal load_x in the units of the plain function.
 * @param std_span Standard deviation of span; an empty cell means zero.
 * @param std_section Standard deviation of section; an empty cell means zero.
 * @param std_load_x Standard deviation of load_x; an empty cell means zero.
 * @returns One row: value, standard deviation, note.
 */
export function influence_moment_u(
  span: number,
  section: number,
  load_x: number,
  std_span: number | null,
  std_section: number | null,
  std_load_x: number | null,
): (number | string)[][] {
  return uncertainRow(
    call(() =>
      engine().f64.influenceMoment(
        { value: span, stdDev: std_span ?? 0 },
        { value: section, stdDev: std_section ?? 0 },
        { value: load_x, stdDev: std_load_x ?? 0 },
      ),
    ),
  );
}

/**
 * Influence value, standard deviation and warning in three cells.
 * @customfunction INFLUENCE_DEFLECTION_U
 * @param span Nominal span in the units of the plain function.
 * @param section Nominal section in the units of the plain function.
 * @param load_x Nominal load_x in the units of the plain function.
 * @param e Nominal e in the units of the plain function.
 * @param i Nominal i in the units of the plain function.
 * @param std_span Standard deviation of span; an empty cell means zero.
 * @param std_section Standard deviation of section; an empty cell means zero.
 * @param std_load_x Standard deviation of load_x; an empty cell means zero.
 * @param std_e Standard deviation of e; an empty cell means zero.
 * @param std_i Standard deviation of i; an empty cell means zero.
 * @returns One row: value, standard deviation, note.
 */
export function influence_deflection_u(
  span: number,
  section: number,
  load_x: number,
  e: number,
  i: number,
  std_span: number | null,
  std_section: number | null,
  std_load_x: number | null,
  std_e: number | null,
  std_i: number | null,
): (number | string)[][] {
  return uncertainRow(
    call(() =>
      engine().f64.influenceDeflection(
        { value: span, stdDev: std_span ?? 0 },
        { value: section, stdDev: std_section ?? 0 },
        { value: load_x, stdDev: std_load_x ?? 0 },
        { value: e, stdDev: std_e ?? 0 },
        { value: i, stdDev: std_i ?? 0 },
      ),
    ),
  );
}

/**
 * Influence value, standard deviation and warning in three cells.
 * @customfunction INFLUENCE_SLOPE_U
 * @param span Nominal span in the units of the plain function.
 * @param section Nominal section in the units of the plain function.
 * @param load_x Nominal load_x in the units of the plain function.
 * @param e Nominal e in the units of the plain function.
 * @param i Nominal i in the units of the plain function.
 * @param std_span Standard deviation of span; an empty cell means zero.
 * @param std_section Standard deviation of section; an empty cell means zero.
 * @param std_load_x Standard deviation of load_x; an empty cell means zero.
 * @param std_e Standard deviation of e; an empty cell means zero.
 * @param std_i Standard deviation of i; an empty cell means zero.
 * @returns One row: value, standard deviation, note.
 */
export function influence_slope_u(
  span: number,
  section: number,
  load_x: number,
  e: number,
  i: number,
  std_span: number | null,
  std_section: number | null,
  std_load_x: number | null,
  std_e: number | null,
  std_i: number | null,
): (number | string)[][] {
  return uncertainRow(
    call(() =>
      engine().f64.influenceSlope(
        { value: span, stdDev: std_span ?? 0 },
        { value: section, stdDev: std_section ?? 0 },
        { value: load_x, stdDev: std_load_x ?? 0 },
        { value: e, stdDev: std_e ?? 0 },
        { value: i, stdDev: std_i ?? 0 },
      ),
    ),
  );
}

/**
 * Returns the name of a numbered closed-form beam kind.
 * @customfunction KIND_NAME
 * @param kind Zero-based beam kind, from 0 through 16.
 * @returns Beam kind name.
 */
export function kind_name(kind: number): string {
  return tableName(engine().kinds, kind, "beam");
}

/**
 * Checks a point-loaded or uniformly loaded beam in one call.
 * @customfunction BEAM_CHECK
 * @param length Beam length, finite and greater than zero.
 * @param case_kind Case code: 0/1 simple, 2/3 cantilever, 4/5 fixed, 6/7 propped; even point, odd uniform.
 * @param a Point-load position; ignored for a uniform load.
 * @param load Point force or uniform load per length.
 * @param e Elastic modulus, finite and greater than zero.
 * @param i Second moment of area, finite and greater than zero.
 * @param extreme_fibre Distance from the neutral axis, finite and greater than zero.
 * @returns One row: reactions, largest shear, extremes, stress, optional span ratio, presence flag.
 */
export function beam_check(
  length: number,
  case_kind: number,
  a: number,
  load: number,
  e: number,
  i: number,
  extreme_fibre: number,
): (number | string)[][] {
  const support = tableName(
    ["simple", "cantilever", "fixed", "propped"],
    Math.floor(case_kind / 2),
    "case",
  );
  if (!Number.isInteger(case_kind)) throw new Error("#VALUE!: case must be an integer");
  const typedSupport = support as "simple" | "cantilever" | "fixed" | "propped";
  const result = call(() =>
    engine().f64.beamCheck({
      length,
      support: typedSupport,
      load: case_kind % 2 === 0 ? { a, p: load } : { w: load },
      e,
      i,
      extremeFibre: extreme_fibre,
    }),
  );
  return [
    [
      result.forceA,
      result.forceB,
      result.momentA,
      result.momentB,
      result.largestShear,
      result.moment.value,
      result.moment.x,
      result.deflection.value,
      result.deflection.x,
      result.stress,
      result.spanRatio ?? "",
      result.spanRatio === null ? 0 : 1,
    ],
  ];
}
