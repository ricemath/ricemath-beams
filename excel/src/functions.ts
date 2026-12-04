import { call, engine } from "./engine.ts";
import type { SpanLoad } from "../../wasm/js/beams.js";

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
