import { call, engine } from "./engine.ts";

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
