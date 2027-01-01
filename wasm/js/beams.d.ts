// @generated number-form sections; remaining declarations are handwritten.
// Hand-written declarations of beams.js. See docs/wasm.md.

export declare const STATUS: {
  readonly OK: 0;
  readonly INVALID_INPUT: 1;
  readonly LENGTH_MISMATCH: 2;
  readonly NO_VALUE: 3;
  readonly NULL_POINTER: 4;
  readonly PANIC: 5;
  readonly UNKNOWN_ERROR: 6;
  readonly BAD_CALL: 100;
};

export declare class BeamsError extends Error {
  constructor(record: {
    status: number;
    code: string;
    input?: string;
    reason?: string;
    expected?: number;
    found?: number;
  });
  name: string;
  status: number;
  code: string;
  input: string;
  reason: string;
  expected: number;
  found: number;
}

/** With no argument, loads the beams.wasm file packaged next to beams.js. */
export declare function load(source?: BufferSource | WebAssembly.Module): Promise<Beams>;

export type What = "new" | "reactions" | "at" | "extremes" | "value";

/** One support layout for `beamCheck`. */
export type CheckSupport = "simple" | "cantilever" | "fixed" | "propped";

/** The load of `beamCheck`: a point force `p` at `a`, or a uniform load `w`. */
export type CheckLoad = { a: number; p: number } | { w: number };

/** The inputs of `beamCheck` (one set of units, for example m, N, Pa). */
export interface BeamCheckInput {
  length: number;
  support: CheckSupport;
  load: CheckLoad;
  e: number;
  i: number;
  extremeFibre: number;
}

/** The record of `beamCheck`; `spanRatio` is `null` when the deflection is 0. */
export interface BeamCheck {
  forceA: number;
  forceB: number;
  momentA: number;
  momentB: number;
  largestShear: number;
  moment: { value: number; x: number };
  deflection: { value: number; x: number };
  stress: number;
  spanRatio: number | null;
}

export type SupportName = "simple-simple" | "fixed-free" | "fixed-fixed" | "fixed-simple";

export type LoadSpec =
  | { kind: "point"; a: number; p: number }
  | { kind: "couple"; a: number; m: number }
  | { kind: "distributed"; a1: number; a2: number; w1: number; w2: number };

export interface SpanLoad {
  length: number;
  w: number;
  p: number;
  a: number;
}

export type NodeSupport = "free" | "pinned" | "fixed";
export interface StiffnessSpan { length: number; e: number; i: number; loads: LoadSpec[] }
export interface SpanSolution { ends: Reactions; deflectionA: number; slopeA: number; deflectionB: number; slopeB: number }

export interface Reactions {
  forceA: number;
  forceB: number;
  momentA: number;
  momentB: number;
}

export interface Response {
  shear: number;
  moment: number;
  slope: number;
  deflection: number;
}

export interface Extremes {
  moment: { value: number; x: number };
  deflection: { value: number; x: number };
}

export interface MovingMoment {
  value: number;
  section: number;
  front: number;
}

export interface SpanEnds {
  momentLeft: number;
  momentRight: number;
  shearLeft: number;
  shearRight: number;
}

export interface Measured { value: number; stdDev: number }
export interface UncertainValue extends Measured { gradient: number[] }
export interface UncertainResult extends UncertainValue { warnings: string[]; unavailable: Record<string, string> }
export interface UncertainReactions { forceA: UncertainValue | null; forceB: UncertainValue | null; momentA: UncertainValue | null; momentB: UncertainValue | null; warnings: string[]; unavailable: Record<string, string> }
export interface UncertainResponse { shear: UncertainValue | null; moment: UncertainValue | null; slope: UncertainValue | null; deflection: UncertainValue | null; warnings: string[]; unavailable: Record<string, string> }
export interface UncertainExtremes { moment: {value: UncertainValue | null; x: UncertainValue | null}; deflection: {value: UncertainValue | null; x: UncertainValue | null}; warnings: string[]; unavailable: Record<string, string> }
export type RatioInput = bigint | { num: bigint; den: bigint };
export type ExactInputs<T, N> = T extends number ? N : T extends string ? T : { [K in keyof T]: ExactInputs<T[K], N> };
export type NumberForms = { [K in keyof Functions as K extends `${string}F32` | `${string}Ratio` | `${string}I64` ? K : never]: Functions[K] };

export interface Functions {
// @generated number forms: tools/gen_wasm_number_forms.py
  influenceReactionAF32(span: number, loadX: number): number;
  influenceReactionARatio(span: RatioInput, loadX: RatioInput): number;
  influenceReactionAI64(span: bigint, loadX: bigint): number;
  influenceReactionBF32(span: number, loadX: number): number;
  influenceReactionBRatio(span: RatioInput, loadX: RatioInput): number;
  influenceReactionBI64(span: bigint, loadX: bigint): number;
  influenceShearF32(span: number, section: number, loadX: number): number;
  influenceShearRatio(span: RatioInput, section: RatioInput, loadX: RatioInput): number;
  influenceShearI64(span: bigint, section: bigint, loadX: bigint): number;
  influenceMomentF32(span: number, section: number, loadX: number): number;
  influenceMomentRatio(span: RatioInput, section: RatioInput, loadX: RatioInput): number;
  influenceMomentI64(span: bigint, section: bigint, loadX: bigint): number;
  influenceDeflectionF32(span: number, section: number, loadX: number, e: number, i: number): number;
  influenceDeflectionRatio(span: RatioInput, section: RatioInput, loadX: RatioInput, e: RatioInput, i: RatioInput): number;
  influenceDeflectionI64(span: bigint, section: bigint, loadX: bigint, e: bigint, i: bigint): number;
  influenceSlopeF32(span: number, section: number, loadX: number, e: number, i: number): number;
  influenceSlopeRatio(span: RatioInput, section: RatioInput, loadX: RatioInput, e: RatioInput, i: RatioInput): number;
  influenceSlopeI64(span: bigint, section: bigint, loadX: bigint, e: bigint, i: bigint): number;
  movingMaxMomentAtF32(span: number, section: number, axles: ArrayLike<number>, spacings: ArrayLike<number>): MovingMoment;
  movingMaxMomentAtRatio(span: RatioInput, section: RatioInput, axles: ArrayLike<RatioInput>, spacings: ArrayLike<RatioInput>): MovingMoment;
  movingMaxMomentAtI64(span: bigint, section: bigint, axles: ArrayLike<bigint>, spacings: ArrayLike<bigint>): MovingMoment;
  movingMaxMomentF32(span: number, axles: ArrayLike<number>, spacings: ArrayLike<number>): MovingMoment;
  movingMaxMomentRatio(span: RatioInput, axles: ArrayLike<RatioInput>, spacings: ArrayLike<RatioInput>): MovingMoment;
  movingMaxMomentI64(span: bigint, axles: ArrayLike<bigint>, spacings: ArrayLike<bigint>): MovingMoment;
  beamCheckF32(input: BeamCheckInput): BeamCheck;
  beamCheckRatio(input: ExactInputs<BeamCheckInput, RatioInput>): BeamCheck;
  beamCheckI64(input: ExactInputs<BeamCheckInput, bigint>): BeamCheck;
// end generated number forms
  call(name: string, what: What, args: ArrayLike<number>): Float64Array;
  reactions(kind: string, args: ArrayLike<number>): Reactions;
  reactions(kind: string, args: ArrayLike<number | Measured>): UncertainReactions;
  at(kind: string, args: ArrayLike<number>, x: number, e: number, i: number): Response;
  at(kind: string, args: ArrayLike<number | Measured>, x: number | Measured, e: number | Measured, i: number | Measured): UncertainResponse;
  extremes(kind: string, args: ArrayLike<number>, e: number, i: number): Extremes;
  extremes(kind: string, args: ArrayLike<number | Measured>, e: number | Measured, i: number | Measured): UncertainExtremes;
  loadedReactions(length: number, supports: SupportName, loads: LoadSpec[]): Reactions;
  loadedAt(length: number, supports: SupportName, loads: LoadSpec[], x: number, e: number, i: number): Response;
  loadedExtremes(length: number, supports: SupportName, loads: LoadSpec[], e: number, i: number): Extremes;
  influenceReactionA(span: number, loadX: number): number;
  influenceReactionA(span: number | Measured, loadX: number | Measured): UncertainResult;
  influenceReactionB(span: number, loadX: number): number;
  influenceReactionB(span: number | Measured, loadX: number | Measured): UncertainResult;
  influenceShear(span: number, section: number, loadX: number): number;
  influenceShear(span: number | Measured, section: number | Measured, loadX: number | Measured): UncertainResult;
  influenceMoment(span: number, section: number, loadX: number): number;
  influenceMoment(span: number | Measured, section: number | Measured, loadX: number | Measured): UncertainResult;
  influenceDeflection(span: number, section: number, loadX: number, e: number, i: number): number;
  influenceDeflection(span: number | Measured, section: number | Measured, loadX: number | Measured, e: number | Measured, i: number | Measured): UncertainResult;
  influenceSlope(span: number, section: number, loadX: number, e: number, i: number): number;
  influenceSlope(span: number | Measured, section: number | Measured, loadX: number | Measured, e: number | Measured, i: number | Measured): UncertainResult;
  /**
   * Reactions, largest shear, extreme moment and deflection, largest bending stress and span ratio
   * of one beam in one call. Plain numbers only: use the measured beam types for measured inputs.
   */
  beamCheck(input: BeamCheckInput): BeamCheck;
  searchExtremes(kind: string, args: ArrayLike<number>, e: number, i: number, couples: ArrayLike<number>): Extremes;
  continuousExtremes(spans: SpanLoad[], e: number, i: number): Extremes[];
  movingMaxMomentAt(span: number, section: number, axles: ArrayLike<number>, spacings: ArrayLike<number>): MovingMoment;
  movingMaxMoment(span: number, axles: ArrayLike<number>, spacings: ArrayLike<number>): MovingMoment;
  continuousSpanEnds(spans: SpanLoad[]): SpanEnds[];
  continuousAt(spans: SpanLoad[], span: number, x: number, e: number, i: number): Response;
}

export interface StiffnessFunctions {
  stiffnessSolve(spans: StiffnessSpan[], supports: NodeSupport[]): SpanSolution[];
  stiffnessAt(spans: StiffnessSpan[], supports: NodeSupport[], span: number, x: number): Response;
}

export interface Beams {
  version: string;
  exports: WebAssembly.Exports;
  functionNames: readonly string[];
  kinds: readonly string[];
  f64: Functions;
  f32: Functions;
  stiffness: { f64: StiffnessFunctions; f32: StiffnessFunctions };
}
