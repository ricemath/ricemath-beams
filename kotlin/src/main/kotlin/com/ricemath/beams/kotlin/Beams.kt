// Copyright (c) 2026 Kevin J. Rice. A thin Kotlin layer over the Java package com.ricemath.beams.
// It does no calculation and makes no native call: each function calls the Java method of the same name.
@file:Suppress("TooManyFunctions")

package com.ricemath.beams.kotlin

import com.ricemath.beams.Beams as J

/** A beam of one kind; see the page for the kinds. */
typealias Beam = J.Beam
/** A load of one kind. */
typealias Load = J.Load
/** A beam with a list of loads. */
typealias LoadedBeam = J.LoadedBeam
/** One span of a continuous beam with an even load and one point force. */
typealias SpanLoad = J.SpanLoad
/** One span for the general stiffness method. */
typealias StiffnessSpan = J.StiffnessSpan
/** Support forces and moments: fields forceA, forceB, momentA, momentB. */
typealias Reactions = J.Reactions
/** Result at one place: fields shear, moment, slope, deflection. */
typealias Response = J.Response
/** Largest moment and deflection with their places. */
typealias Extremes = J.Extremes
/** Result of a moving load search: fields value, section, front. */
typealias MovingMoment = J.MovingMoment
/** Moments and shear at the ends of one span. */
typealias SpanEnds = J.SpanEnds
/** Solution of one span of the stiffness method. */
typealias SpanSolution = J.SpanSolution
/** Single precision beam. */
typealias BeamF32 = J.BeamF32
/** Single precision load. */
typealias LoadF32 = J.LoadF32
/** Single precision loaded beam. */
typealias LoadedBeamF32 = J.LoadedBeamF32
/** Single precision span load. */
typealias SpanLoadF32 = J.SpanLoadF32
/** Single precision stiffness span. */
typealias StiffnessSpanF32 = J.StiffnessSpanF32
/** Single precision reactions. */
typealias ReactionsF32 = J.ReactionsF32
/** Single precision response. */
typealias ResponseF32 = J.ResponseF32
/** Single precision extremes. */
typealias ExtremesF32 = J.ExtremesF32
/** Single precision moving load result. */
typealias MovingMomentF32 = J.MovingMomentF32
/** Single precision span ends. */
typealias SpanEndsF32 = J.SpanEndsF32
/** Single precision span solution. */
typealias SpanSolutionF32 = J.SpanSolutionF32
/** A value and its standard deviation. */
typealias Measured = com.ricemath.beams.Measured
/** A result with a standard deviation, a gradient and notes. */
typealias MeasuredOut = com.ricemath.beams.MeasuredOut
/** A beam with measured values. */
typealias MeasuredBeam = J.MeasuredBeam
/** Reactions with standard deviations. */
typealias ReactionsU = J.ReactionsU
/** Response with standard deviations. */
typealias ResponseU = J.ResponseU
/** Extremes with standard deviations. */
typealias ExtremesU = J.ExtremesU
/** The error of the library. Use [kind], [field] and [reason]. */
typealias BeamsException = com.ricemath.beams.BeamsException

/** The error kinds. */
typealias ErrorKind = com.ricemath.beams.BeamsException.Kind
/** The error kind. */
val BeamsException.errorKind: ErrorKind get() = kind()
/** The name of the rejected input. */
val BeamsException.field: String get() = detail().field()
/** The reason text of the error. */
val BeamsException.reason: String get() = detail().reason()

/** Makes a beam. Unused values are 0. @param kind beam kind, 0 to 16 */
fun beam(kind: Int, a0: Double, a1: Double = 0.0, a2: Double = 0.0, a3: Double = 0.0): Beam = Beam(kind, a0, a1, a2, a3)
/** Makes a load. @param kind 0 point force, 1 couple, 2 distributed */
fun load(kind: Int, a0: Double, a1: Double = 0.0, a2: Double = 0.0, a3: Double = 0.0): Load = Load(kind, a0, a1, a2, a3)
/** Makes a loaded beam. @param supports 0 to 3 */
fun loadedBeam(length: Double, supports: Int = 0, loads: Array<Load> = emptyArray()): LoadedBeam = LoadedBeam(length, supports, loads)
/** Makes a span load with an even load [w] and one point force [p] at [a]. */
fun spanLoad(length: Double, w: Double = 0.0, p: Double = 0.0, a: Double = 0.0): SpanLoad = SpanLoad(length, w, p, a)
/** Makes a stiffness span. */
fun stiffnessSpan(length: Double, e: Double, i: Double, loads: Array<Load> = emptyArray()): StiffnessSpan = StiffnessSpan(length, e, i, loads)
/** Makes a single precision beam. */
fun beamF32(kind: Int, a0: Float, a1: Float = 0f, a2: Float = 0f, a3: Float = 0f): BeamF32 = BeamF32(kind, a0, a1, a2, a3)
/** Makes a single precision load. */
fun loadF32(kind: Int, a0: Float, a1: Float = 0f, a2: Float = 0f, a3: Float = 0f): LoadF32 = LoadF32(kind, a0, a1, a2, a3)
/** Makes a single precision loaded beam. */
fun loadedBeamF32(length: Float, supports: Int = 0, loads: Array<LoadF32> = emptyArray()): LoadedBeamF32 = LoadedBeamF32(length, supports, loads)
/** Makes a single precision span load. */
fun spanLoadF32(length: Float, w: Float = 0f, p: Float = 0f, a: Float = 0f): SpanLoadF32 = SpanLoadF32(length, w, p, a)
/** Makes a single precision stiffness span. */
fun stiffnessSpanF32(length: Float, e: Float, i: Float, loads: Array<LoadF32> = emptyArray()): StiffnessSpanF32 = StiffnessSpanF32(length, e, i, loads)
/** Makes a measured number; a standard deviation of 0 is an exact input. */
fun measured(value: Double, stdDev: Double = 0.0): Measured = Measured(value, stdDev)
/** Makes a beam with measured values; unused values are exact 0. */
fun measuredBeam(kind: Int, a0: Measured, a1: Measured = Measured.exact(0.0), a2: Measured = Measured.exact(0.0), a3: Measured = Measured.exact(0.0)): MeasuredBeam = MeasuredBeam(kind, a0, a1, a2, a3)


/** Reactions of a beam. */
fun reactions(beam: Beam): Reactions = J.reactions(beam)

/** Result at place [x]; [e] and [i] default to 1. */
fun at(beam: Beam, x: Double, e: Double = 1.0, i: Double = 1.0): Response = J.at(beam, x, e, i)

/** Largest moment and deflection. */
fun extremes(beam: Beam, e: Double = 1.0, i: Double = 1.0): Extremes = J.extremes(beam, e, i)

/** Extremes with the couples that the beam needs. */
fun searchExtremes(beam: Beam, e: Double = 1.0, i: Double = 1.0, couples: DoubleArray = DoubleArray(0)): Extremes = J.searchExtremes(beam, e, i, couples)

/** Single precision reactions. */
fun reactions(beam: BeamF32): ReactionsF32 = J.reactions(beam)

/** Single precision result at [x]. */
fun at(beam: BeamF32, x: Float, e: Float = 1f, i: Float = 1f): ResponseF32 = J.at(beam, x, e, i)

/** Single precision extremes. */
fun extremes(beam: BeamF32, e: Float = 1f, i: Float = 1f): ExtremesF32 = J.extremes(beam, e, i)

/** Single precision extremes with couples. */
fun searchExtremes(beam: BeamF32, e: Float = 1f, i: Float = 1f, couples: FloatArray = FloatArray(0)): ExtremesF32 = J.searchExtremes(beam, e, i, couples)

/** Reactions of a loaded beam. */
fun loadedReactions(beam: LoadedBeam): Reactions = J.loadedReactions(beam)

/** Result of a loaded beam at [x]. */
fun loadedAt(beam: LoadedBeam, x: Double, e: Double = 1.0, i: Double = 1.0): Response = J.loadedAt(beam, x, e, i)

/** Extremes of a loaded beam. */
fun loadedExtremes(beam: LoadedBeam, e: Double = 1.0, i: Double = 1.0): Extremes = J.loadedExtremes(beam, e, i)

/** Single precision reactions of a loaded beam. */
fun loadedReactions(beam: LoadedBeamF32): ReactionsF32 = J.loadedReactions(beam)

/** Single precision result of a loaded beam. */
fun loadedAt(beam: LoadedBeamF32, x: Float, e: Float = 1f, i: Float = 1f): ResponseF32 = J.loadedAt(beam, x, e, i)

/** Single precision extremes of a loaded beam. */
fun loadedExtremes(beam: LoadedBeamF32, e: Float = 1f, i: Float = 1f): ExtremesF32 = J.loadedExtremes(beam, e, i)

/** Influence line value (double precision): effect at the place for one unit force. */
fun influenceReactionA(span: Double, loadX: Double): Double = J.influenceReactionA(span, loadX)

/** Influence line value (single precision): effect at the place for one unit force. */
fun influenceReactionA(span: Float, loadX: Float): Float = J.influenceReactionA(span, loadX)

/** Influence line value (double precision): effect at the place for one unit force. */
fun influenceReactionB(span: Double, loadX: Double): Double = J.influenceReactionB(span, loadX)

/** Influence line value (single precision): effect at the place for one unit force. */
fun influenceReactionB(span: Float, loadX: Float): Float = J.influenceReactionB(span, loadX)

/** Influence line value (double precision): effect at the place for one unit force. */
fun influenceShear(span: Double, section: Double, loadX: Double): Double = J.influenceShear(span, section, loadX)

/** Influence line value (single precision): effect at the place for one unit force. */
fun influenceShear(span: Float, section: Float, loadX: Float): Float = J.influenceShear(span, section, loadX)

/** Influence line value (double precision): effect at the place for one unit force. */
fun influenceMoment(span: Double, section: Double, loadX: Double): Double = J.influenceMoment(span, section, loadX)

/** Influence line value (single precision): effect at the place for one unit force. */
fun influenceMoment(span: Float, section: Float, loadX: Float): Float = J.influenceMoment(span, section, loadX)

/** Influence line value (double precision): effect at the place for one unit force. */
fun influenceDeflection(span: Double, section: Double, loadX: Double, e: Double, i: Double): Double = J.influenceDeflection(span, section, loadX, e, i)

/** Influence line value (single precision): effect at the place for one unit force. */
fun influenceDeflection(span: Float, section: Float, loadX: Float, e: Float, i: Float): Float = J.influenceDeflection(span, section, loadX, e, i)

/** Influence line value (double precision): effect at the place for one unit force. */
fun influenceSlope(span: Double, section: Double, loadX: Double, e: Double, i: Double): Double = J.influenceSlope(span, section, loadX, e, i)

/** Influence line value (single precision): effect at the place for one unit force. */
fun influenceSlope(span: Float, section: Float, loadX: Float, e: Float, i: Float): Float = J.influenceSlope(span, section, loadX, e, i)

/** Solves a chain of spans by the stiffness method. */
fun stiffnessSolve(spans: Array<StiffnessSpan>, supports: IntArray): Array<SpanSolution> = J.stiffnessSolve(spans, supports)

/** Result at local place [x] of span number [span] (from 0). */
fun stiffnessAt(spans: Array<StiffnessSpan>, supports: IntArray, span: Long, x: Double): Response = J.stiffnessAt(spans, supports, span, x)

/** Single precision stiffness solution. */
fun stiffnessSolve(spans: Array<StiffnessSpanF32>, supports: IntArray): Array<SpanSolutionF32> = J.stiffnessSolve(spans, supports)

/** Single precision stiffness result at [x]. */
fun stiffnessAt(spans: Array<StiffnessSpanF32>, supports: IntArray, span: Long, x: Float): ResponseF32 = J.stiffnessAt(spans, supports, span, x)

/** Largest moment at [section] for axle loads that move. */
fun movingMaxMomentAt(span: Double, section: Double, axles: DoubleArray, spacings: DoubleArray): MovingMoment = J.movingMaxMomentAt(span, section, axles, spacings)

/** Largest moment anywhere for axle loads that move. */
fun movingMaxMoment(span: Double, axles: DoubleArray, spacings: DoubleArray): MovingMoment = J.movingMaxMoment(span, axles, spacings)

/** Single precision moving load moment at [section]. */
fun movingMaxMomentAt(span: Float, section: Float, axles: FloatArray, spacings: FloatArray): MovingMomentF32 = J.movingMaxMomentAt(span, section, axles, spacings)

/** Single precision moving load moment. */
fun movingMaxMoment(span: Float, axles: FloatArray, spacings: FloatArray): MovingMomentF32 = J.movingMaxMoment(span, axles, spacings)

/** End moments and shear of each span of a continuous beam. */
fun continuousSpanEnds(spans: Array<SpanLoad>): Array<SpanEnds> = J.continuousSpanEnds(spans)

/** Result of a continuous beam at local place [x] of span [span]. */
fun continuousAt(spans: Array<SpanLoad>, span: Long, x: Double, e: Double = 1.0, i: Double = 1.0): Response = J.continuousAt(spans, span, x, e, i)

/** Single precision span ends. */
fun continuousSpanEnds(spans: Array<SpanLoadF32>): Array<SpanEndsF32> = J.continuousSpanEnds(spans)

/** Single precision continuous result. */
fun continuousAt(spans: Array<SpanLoadF32>, span: Long, x: Float, e: Float = 1f, i: Float = 1f): ResponseF32 = J.continuousAt(spans, span, x, e, i)

/** Largest moment and deflection in each span. */
fun continuousExtremes(spans: Array<SpanLoad>, e: Double = 1.0, i: Double = 1.0): Array<Extremes> = J.continuousExtremes(spans, e, i)

/** Single precision extremes of each span. */
fun continuousExtremes(spans: Array<SpanLoadF32>, e: Float = 1f, i: Float = 1f): Array<ExtremesF32> = J.continuousExtremes(spans, e, i)

/** Error kind of a C status code. */
fun errorKind(code: Int): ErrorKind = J.errorKind(code)

/** Name of the error kind of a C status code. */
fun errorKindName(code: Int): String = J.errorKindName(code)

/** Name of a C status number. */
fun statusName(status: Int): String = J.statusName(status)

/** Name of a beam kind number. */
fun kindName(kind: Int): String = J.kindName(kind)

/** Version text of the C library. */
fun version(): String = J.version()

/** Reactions with standard deviations. */
fun reactions(beam: MeasuredBeam): ReactionsU = J.reactions(beam)

/** Result at [x] with standard deviations. */
fun at(beam: MeasuredBeam, x: Measured, e: Measured = Measured.exact(1.0), i: Measured = Measured.exact(1.0)): ResponseU = J.at(beam, x, e, i)

/** Extremes with standard deviations. */
fun extremes(beam: MeasuredBeam, e: Measured = Measured.exact(1.0), i: Measured = Measured.exact(1.0)): ExtremesU = J.extremes(beam, e, i)

/** Reactions from arrays of values, standard deviations and a row-major correlation matrix (null for none). */
fun reactionsPropagate(kind: Int, values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): Array<MeasuredOut> = J.reactionsPropagate(kind, values, stdDevs, corr)

/** Result at a place from arrays; values end with x, e, i. */
fun atPropagate(kind: Int, values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): Array<MeasuredOut> = J.atPropagate(kind, values, stdDevs, corr)

/** Extremes from arrays; values end with e, i. */
fun extremesPropagate(kind: Int, values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): Array<MeasuredOut> = J.extremesPropagate(kind, values, stdDevs, corr)

/** Influence line from arrays; [function] is a name such as influence_moment. */
fun influencePropagate(function: String, values: DoubleArray, stdDevs: DoubleArray, corr: DoubleArray? = null): MeasuredOut = J.influencePropagate(function, values, stdDevs, corr)

/** Influence line value with a standard deviation. */
fun influenceReactionA(span: Measured, loadX: Measured): MeasuredOut = J.influenceReactionA(span, loadX)

/** Influence line value with a standard deviation. */
fun influenceReactionB(span: Measured, loadX: Measured): MeasuredOut = J.influenceReactionB(span, loadX)

/** Influence line value with a standard deviation. */
fun influenceShear(span: Measured, section: Measured, loadX: Measured): MeasuredOut = J.influenceShear(span, section, loadX)

/** Influence line value with a standard deviation. */
fun influenceMoment(span: Measured, section: Measured, loadX: Measured): MeasuredOut = J.influenceMoment(span, section, loadX)

/** Influence line value with a standard deviation. */
fun influenceDeflection(span: Measured, section: Measured, loadX: Measured, e: Measured, i: Measured): MeasuredOut = J.influenceDeflection(span, section, loadX, e, i)

/** Influence line value with a standard deviation. */
fun influenceSlope(span: Measured, section: Measured, loadX: Measured, e: Measured, i: Measured): MeasuredOut = J.influenceSlope(span, section, loadX, e, i)
