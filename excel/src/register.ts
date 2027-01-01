import { load } from "../../wasm/js/beams.js";
import { setEngine, setErrorFactory } from "./engine.ts";
import * as functions from "./functions.ts";

declare const Office: { onReady(callback: () => Promise<void>): void };
declare const CustomFunctions: {
  associate(id: string, fn: (...args: never[]) => unknown): void;
  Error: new (code: string, message: string) => Error;
  ErrorCode: { invalidNumber: string; notAvailable: string; invalidValue: string };
};

export const registrations = {
  KIND_NAME: functions.kind_name,
  BEAM_CHECK: functions.beam_check,
  INFLUENCE_REACTION_A_U: functions.influence_reaction_a_u,
  INFLUENCE_REACTION_B_U: functions.influence_reaction_b_u,
  INFLUENCE_SHEAR_U: functions.influence_shear_u,
  INFLUENCE_MOMENT_U: functions.influence_moment_u,
  INFLUENCE_DEFLECTION_U: functions.influence_deflection_u,
  INFLUENCE_SLOPE_U: functions.influence_slope_u,

  INFLUENCE_REACTION_A: functions.influence_reaction_a,
  INFLUENCE_REACTION_B: functions.influence_reaction_b,
  INFLUENCE_SHEAR: functions.influence_shear,
  INFLUENCE_MOMENT: functions.influence_moment,
  INFLUENCE_DEFLECTION: functions.influence_deflection,
  INFLUENCE_SLOPE: functions.influence_slope,
  MOVING_MAX_MOMENT_AT: functions.moving_max_moment_at,
  MOVING_MAX_MOMENT: functions.moving_max_moment,
  SEARCH_EXTREMES: functions.search_extremes,
  CONTINUOUS_SPAN_ENDS: functions.continuous_span_ends,
  CONTINUOUS_AT: functions.continuous_at,
  CONTINUOUS_EXTREMES: functions.continuous_extremes,
  LOADED_REACTIONS: functions.loaded_reactions,
  LOADED_AT: functions.loaded_at,
  LOADED_EXTREMES: functions.loaded_extremes,
  STIFFNESS_SOLVE: functions.stiffness_solve,
  STIFFNESS_AT: functions.stiffness_at,
};

Office.onReady(async (): Promise<void> => {
  const response = await fetch(new URL("ricemath_beams_wasm.wasm", import.meta.url));
  if (!response.ok) throw new Error(`BEAMS module fetch failed: ${String(response.status)}`);
  setEngine(await load(await response.arrayBuffer()));
  setErrorFactory((code, message): Error => {
    const codes = {
      "#NUM!": CustomFunctions.ErrorCode.invalidNumber,
      "#N/A": CustomFunctions.ErrorCode.notAvailable,
      "#VALUE!": CustomFunctions.ErrorCode.invalidValue,
    };
    return new CustomFunctions.Error(codes[code], message);
  });
  for (const [id, fn] of Object.entries(registrations)) CustomFunctions.associate(id, fn);
});
