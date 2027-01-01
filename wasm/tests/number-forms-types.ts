// Compile-time examples of every kind of number-form signature.
import type { Beams, BeamCheck, MovingMoment, RatioInput } from "../js/beams.js";

declare const beams: Beams;
const ratio: RatioInput = { num: 1n, den: 3n };
const single: number = beams.f64.influenceReactionAF32(4, 2);
const rounded: number = beams.f32.influenceReactionARatio(4n, ratio);
const integer: number = beams.f64.influenceReactionAI64(4n, 2n);
const moving: MovingMoment = beams.f64.movingMaxMomentRatio(30n, [10n, ratio], [2n]);
const check: BeamCheck = beams.f64.beamCheckRatio({
  length: 6n, support: "simple", load: { w: ratio }, e: 210000000000n,
  i: ratio, extremeFibre: ratio,
});
// @ts-expect-error The integer form takes bigint numeric inputs.
beams.f64.influenceReactionAI64(4, 2);
// @ts-expect-error Ratio parts must be bigint.
beams.f64.influenceReactionARatio({ num: 4, den: 1 }, 2n);
// @ts-expect-error The rounded result is a number, not an exact ratio.
const exact: RatioInput = beams.f64.influenceReactionARatio(4n, 2n);
void [single, rounded, integer, moving, check, exact];
