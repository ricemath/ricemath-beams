package com.ricemath.beams;

import java.lang.foreign.*;
import java.lang.invoke.MethodHandle;
import java.util.Arrays;
import java.util.concurrent.ConcurrentHashMap;

/** Beam analysis through the C library. Use one consistent system of units.
 * Positive loads act downward, support forces upward, and deflections upward.
 * Every computing call owns a confined arena and returns only Java values.
 */
public final class Beams {
    private Beams() {}
    private static final SymbolLookup LIBRARY = NativeLibrary.load();
    private static final Linker LINKER = Linker.nativeLinker();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();
    private static final ValueLayout.OfLong SIZE = ValueLayout.JAVA_LONG;
    static {
        if (ValueLayout.ADDRESS.byteSize() != 8 || LINKER.canonicalLayouts().get("size_t").byteSize() != 8) {
            throw new UnsupportedOperationException("The Java binding requires a 64-bit C ABI");
        }
    }

    @SuppressWarnings("restricted") // FFM downcalls use the checked C header signatures.
    static Object invoke(String name, MemoryLayout result, Object... args) {
        MemoryLayout[] layouts = Arrays.stream(args).map(v -> {
            if (v instanceof Double) return ValueLayout.JAVA_DOUBLE;
            if (v instanceof Float) return ValueLayout.JAVA_FLOAT;
            if (v instanceof Integer) return ValueLayout.JAVA_INT;
            if (v instanceof Long) return SIZE;
            return ValueLayout.ADDRESS;
        }).toArray(MemoryLayout[]::new);
        MethodHandle handle = HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find("rm_beams_" + key).orElseThrow(() -> new UnsatisfiedLinkError(key)),
            FunctionDescriptor.of(result, layouts)));
        try {
            return handle.invokeWithArguments(args);
        } catch (RuntimeException | Error ex) {
            throw ex;
        } catch (Throwable ex) {
            throw new IllegalStateException("Native invocation failed: " + name, ex);
        }
    }

    private static double[] call(Arena arena, String name, boolean single, int fields, Object... inputs) {
        MemorySegment out = arena.allocate(Math.max(1, fields) * (single ? 4L : 8L), single ? 4 : 8);
        MemorySegment detail = arena.allocate(208, 8);
        Object[] args = Arrays.copyOf(inputs, inputs.length + 2);
        args[inputs.length] = out;
        args[inputs.length + 1] = detail;
        int code = (Integer) invoke(name + (single ? "_f32" : ""), ValueLayout.JAVA_INT, args);
        if (code != 0) throw new BeamsException(detail);
        double[] values = new double[fields];
        for (int k = 0; k < fields; k++) values[k] = get(out, k * (single ? 4L : 8L), single);
        return values;
    }

    private static double get(MemorySegment m, long offset, boolean single) {
        return single ? m.get(ValueLayout.JAVA_FLOAT, offset) : m.get(ValueLayout.JAVA_DOUBLE, offset);
    }
    private static void put(MemorySegment m, long offset, double value, boolean single) {
        if (single) m.set(ValueLayout.JAVA_FLOAT, offset, (float) value);
        else m.set(ValueLayout.JAVA_DOUBLE, offset, value);
    }
    private static MemorySegment numbers(Arena a, double[] values) { return a.allocateFrom(ValueLayout.JAVA_DOUBLE, values); }
    private static MemorySegment numbers(Arena a, float[] values) { return a.allocateFrom(ValueLayout.JAVA_FLOAT, values); }
    private static MemorySegment nodes(Arena a, int[] values) { return a.allocateFrom(ValueLayout.JAVA_INT, values); }

    /** Beam values in caller units.
     * @param kind kind value (constructor order for a0 through a3)
     * @param a0 a0 value (constructor order for a0 through a3)
     * @param a1 a1 value (constructor order for a0 through a3)
     * @param a2 a2 value (constructor order for a0 through a3)
     * @param a3 a3 value (constructor order for a0 through a3)
     */
    public record Beam(int kind, double a0, double a1, double a2, double a3) {
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(40, 8);
            m.set(ValueLayout.JAVA_INT, 0, kind);
            put(m, 8, a0, false);
            put(m, 16, a1, false);
            put(m, 24, a2, false);
            put(m, 32, a3, false);
            return m;
        }
    }

    /** Load values in caller units.
     * @param kind kind value (constructor order for a0 through a3)
     * @param a0 a0 value (constructor order for a0 through a3)
     * @param a1 a1 value (constructor order for a0 through a3)
     * @param a2 a2 value (constructor order for a0 through a3)
     * @param a3 a3 value (constructor order for a0 through a3)
     */
    public record Load(int kind, double a0, double a1, double a2, double a3) {
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(40, 8);
            m.set(ValueLayout.JAVA_INT, 0, kind);
            put(m, 8, a0, false);
            put(m, 16, a1, false);
            put(m, 24, a2, false);
            put(m, 32, a3, false);
            return m;
        }
    }

    /** LoadedBeam values in caller units.
     * @param length length value (constructor order for a0 through a3)
     * @param supports supports value (constructor order for a0 through a3)
     * @param loads loads value (constructor order for a0 through a3)
     */
    public record LoadedBeam(double length, int supports, Load[] loads) {
        /** Copies the load array. */
        public LoadedBeam { loads = loads.clone(); }
        /** Returns a copy of the loads.
     * @return loads */
        @Override public Load[] loads() { return loads.clone(); }
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(32, 8);
            put(m, 0, length, false);
            m.set(ValueLayout.JAVA_INT, 8, supports);
            m.set(ValueLayout.ADDRESS, 16, nativeArray(arena, loads));
            m.set(SIZE, 24, loads.length);
            return m;
        }
    }

    /** SpanLoad values in caller units.
     * @param length length value (constructor order for a0 through a3)
     * @param w w value (constructor order for a0 through a3)
     * @param p p value (constructor order for a0 through a3)
     * @param a a value (constructor order for a0 through a3)
     */
    public record SpanLoad(double length, double w, double p, double a) {
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(32, 8);
            put(m, 0, length, false);
            put(m, 8, w, false);
            put(m, 16, p, false);
            put(m, 24, a, false);
            return m;
        }
    }

    /** StiffnessSpan values in caller units.
     * @param length length value (constructor order for a0 through a3)
     * @param e e value (constructor order for a0 through a3)
     * @param i i value (constructor order for a0 through a3)
     * @param loads loads value (constructor order for a0 through a3)
     */
    public record StiffnessSpan(double length, double e, double i, Load[] loads) {
        /** Copies the load array. */
        public StiffnessSpan { loads = loads.clone(); }
        /** Returns a copy of the loads.
     * @return loads */
        @Override public Load[] loads() { return loads.clone(); }
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(40, 8);
            put(m, 0, length, false);
            put(m, 8, e, false);
            put(m, 16, i, false);
            m.set(ValueLayout.ADDRESS, 24, nativeArray(arena, loads));
            m.set(SIZE, 32, loads.length);
            return m;
        }
    }

    /** Reactions values in caller units.
     * @param forceA forceA value (constructor order for a0 through a3)
     * @param forceB forceB value (constructor order for a0 through a3)
     * @param momentA momentA value (constructor order for a0 through a3)
     * @param momentB momentB value (constructor order for a0 through a3)
     */
    public record Reactions(double forceA, double forceB, double momentA, double momentB) {
    }

    /** Response values in caller units.
     * @param shear shear value (constructor order for a0 through a3)
     * @param moment moment value (constructor order for a0 through a3)
     * @param slope slope value (constructor order for a0 through a3)
     * @param deflection deflection value (constructor order for a0 through a3)
     */
    public record Response(double shear, double moment, double slope, double deflection) {
    }

    /** Extremes values in caller units.
     * @param momentValue momentValue value (constructor order for a0 through a3)
     * @param momentX momentX value (constructor order for a0 through a3)
     * @param deflectionValue deflectionValue value (constructor order for a0 through a3)
     * @param deflectionX deflectionX value (constructor order for a0 through a3)
     */
    public record Extremes(double momentValue, double momentX, double deflectionValue, double deflectionX) {
    }

    /** MovingMoment values in caller units.
     * @param value value value (constructor order for a0 through a3)
     * @param section section value (constructor order for a0 through a3)
     * @param front front value (constructor order for a0 through a3)
     */
    public record MovingMoment(double value, double section, double front) {
    }

    /** SpanEnds values in caller units.
     * @param momentLeft momentLeft value (constructor order for a0 through a3)
     * @param momentRight momentRight value (constructor order for a0 through a3)
     * @param shearLeft shearLeft value (constructor order for a0 through a3)
     * @param shearRight shearRight value (constructor order for a0 through a3)
     */
    public record SpanEnds(double momentLeft, double momentRight, double shearLeft, double shearRight) {
    }

    /** SpanSolution values in caller units.
     * @param forceA forceA value (constructor order for a0 through a3)
     * @param forceB forceB value (constructor order for a0 through a3)
     * @param momentA momentA value (constructor order for a0 through a3)
     * @param momentB momentB value (constructor order for a0 through a3)
     * @param deflectionA deflectionA value (constructor order for a0 through a3)
     * @param slopeA slopeA value (constructor order for a0 through a3)
     * @param deflectionB deflectionB value (constructor order for a0 through a3)
     * @param slopeB slopeB value (constructor order for a0 through a3)
     */
    public record SpanSolution(double forceA, double forceB, double momentA, double momentB, double deflectionA, double slopeA, double deflectionB, double slopeB) {
    }
    private static MemorySegment nativeArray(Arena arena, Load[] items) {
        MemorySegment m = arena.allocate(Math.max(1, items.length) * 40L, 8);
        for (int k = 0; k < items.length; k++) MemorySegment.copy(items[k].nativeValue(arena), 0, m, k * 40L, 40);
        return m;
    }
    private static MemorySegment nativeArray(Arena arena, SpanLoad[] items) {
        MemorySegment m = arena.allocate(Math.max(1, items.length) * 32L, 8);
        for (int k = 0; k < items.length; k++) MemorySegment.copy(items[k].nativeValue(arena), 0, m, k * 32L, 32);
        return m;
    }
    private static MemorySegment nativeArray(Arena arena, StiffnessSpan[] items) {
        MemorySegment m = arena.allocate(Math.max(1, items.length) * 40L, 8);
        for (int k = 0; k < items.length; k++) MemorySegment.copy(items[k].nativeValue(arena), 0, m, k * 40L, 40);
        return m;
    }

    /** Beam values in caller units.
     * @param kind kind value (constructor order for a0 through a3)
     * @param a0 a0 value (constructor order for a0 through a3)
     * @param a1 a1 value (constructor order for a0 through a3)
     * @param a2 a2 value (constructor order for a0 through a3)
     * @param a3 a3 value (constructor order for a0 through a3)
     */
    public record BeamF32(int kind, float a0, float a1, float a2, float a3) {
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(20, 4);
            m.set(ValueLayout.JAVA_INT, 0, kind);
            put(m, 4, a0, true);
            put(m, 8, a1, true);
            put(m, 12, a2, true);
            put(m, 16, a3, true);
            return m;
        }
    }

    /** Load values in caller units.
     * @param kind kind value (constructor order for a0 through a3)
     * @param a0 a0 value (constructor order for a0 through a3)
     * @param a1 a1 value (constructor order for a0 through a3)
     * @param a2 a2 value (constructor order for a0 through a3)
     * @param a3 a3 value (constructor order for a0 through a3)
     */
    public record LoadF32(int kind, float a0, float a1, float a2, float a3) {
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(20, 4);
            m.set(ValueLayout.JAVA_INT, 0, kind);
            put(m, 4, a0, true);
            put(m, 8, a1, true);
            put(m, 12, a2, true);
            put(m, 16, a3, true);
            return m;
        }
    }

    /** LoadedBeam values in caller units.
     * @param length length value (constructor order for a0 through a3)
     * @param supports supports value (constructor order for a0 through a3)
     * @param loads loads value (constructor order for a0 through a3)
     */
    public record LoadedBeamF32(float length, int supports, LoadF32[] loads) {
        /** Copies the load array. */
        public LoadedBeamF32 { loads = loads.clone(); }
        /** Returns a copy of the loads.
     * @return loads */
        @Override public LoadF32[] loads() { return loads.clone(); }
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(32, 8);
            put(m, 0, length, true);
            m.set(ValueLayout.JAVA_INT, 4, supports);
            m.set(ValueLayout.ADDRESS, 8, nativeArray(arena, loads));
            m.set(SIZE, 16, loads.length);
            return m;
        }
    }

    /** SpanLoad values in caller units.
     * @param length length value (constructor order for a0 through a3)
     * @param w w value (constructor order for a0 through a3)
     * @param p p value (constructor order for a0 through a3)
     * @param a a value (constructor order for a0 through a3)
     */
    public record SpanLoadF32(float length, float w, float p, float a) {
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(16, 8);
            put(m, 0, length, true);
            put(m, 4, w, true);
            put(m, 8, p, true);
            put(m, 12, a, true);
            return m;
        }
    }

    /** StiffnessSpan values in caller units.
     * @param length length value (constructor order for a0 through a3)
     * @param e e value (constructor order for a0 through a3)
     * @param i i value (constructor order for a0 through a3)
     * @param loads loads value (constructor order for a0 through a3)
     */
    public record StiffnessSpanF32(float length, float e, float i, LoadF32[] loads) {
        /** Copies the load array. */
        public StiffnessSpanF32 { loads = loads.clone(); }
        /** Returns a copy of the loads.
     * @return loads */
        @Override public LoadF32[] loads() { return loads.clone(); }
        private MemorySegment nativeValue(Arena arena) {
            MemorySegment m = arena.allocate(32, 8);
            put(m, 0, length, true);
            put(m, 4, e, true);
            put(m, 8, i, true);
            m.set(ValueLayout.ADDRESS, 16, nativeArray(arena, loads));
            m.set(SIZE, 24, loads.length);
            return m;
        }
    }

    /** Reactions values in caller units.
     * @param forceA forceA value (constructor order for a0 through a3)
     * @param forceB forceB value (constructor order for a0 through a3)
     * @param momentA momentA value (constructor order for a0 through a3)
     * @param momentB momentB value (constructor order for a0 through a3)
     */
    public record ReactionsF32(float forceA, float forceB, float momentA, float momentB) {
    }

    /** Response values in caller units.
     * @param shear shear value (constructor order for a0 through a3)
     * @param moment moment value (constructor order for a0 through a3)
     * @param slope slope value (constructor order for a0 through a3)
     * @param deflection deflection value (constructor order for a0 through a3)
     */
    public record ResponseF32(float shear, float moment, float slope, float deflection) {
    }

    /** Extremes values in caller units.
     * @param momentValue momentValue value (constructor order for a0 through a3)
     * @param momentX momentX value (constructor order for a0 through a3)
     * @param deflectionValue deflectionValue value (constructor order for a0 through a3)
     * @param deflectionX deflectionX value (constructor order for a0 through a3)
     */
    public record ExtremesF32(float momentValue, float momentX, float deflectionValue, float deflectionX) {
    }

    /** MovingMoment values in caller units.
     * @param value value value (constructor order for a0 through a3)
     * @param section section value (constructor order for a0 through a3)
     * @param front front value (constructor order for a0 through a3)
     */
    public record MovingMomentF32(float value, float section, float front) {
    }

    /** SpanEnds values in caller units.
     * @param momentLeft momentLeft value (constructor order for a0 through a3)
     * @param momentRight momentRight value (constructor order for a0 through a3)
     * @param shearLeft shearLeft value (constructor order for a0 through a3)
     * @param shearRight shearRight value (constructor order for a0 through a3)
     */
    public record SpanEndsF32(float momentLeft, float momentRight, float shearLeft, float shearRight) {
    }

    /** SpanSolution values in caller units.
     * @param forceA forceA value (constructor order for a0 through a3)
     * @param forceB forceB value (constructor order for a0 through a3)
     * @param momentA momentA value (constructor order for a0 through a3)
     * @param momentB momentB value (constructor order for a0 through a3)
     * @param deflectionA deflectionA value (constructor order for a0 through a3)
     * @param slopeA slopeA value (constructor order for a0 through a3)
     * @param deflectionB deflectionB value (constructor order for a0 through a3)
     * @param slopeB slopeB value (constructor order for a0 through a3)
     */
    public record SpanSolutionF32(float forceA, float forceB, float momentA, float momentB, float deflectionA, float slopeA, float deflectionB, float slopeB) {
    }
    private static MemorySegment nativeArray(Arena arena, LoadF32[] items) {
        MemorySegment m = arena.allocate(Math.max(1, items.length) * 20L, 8);
        for (int k = 0; k < items.length; k++) MemorySegment.copy(items[k].nativeValue(arena), 0, m, k * 20L, 20);
        return m;
    }
    private static MemorySegment nativeArray(Arena arena, SpanLoadF32[] items) {
        MemorySegment m = arena.allocate(Math.max(1, items.length) * 16L, 8);
        for (int k = 0; k < items.length; k++) MemorySegment.copy(items[k].nativeValue(arena), 0, m, k * 16L, 16);
        return m;
    }
    private static MemorySegment nativeArray(Arena arena, StiffnessSpanF32[] items) {
        MemorySegment m = arena.allocate(Math.max(1, items.length) * 32L, 8);
        for (int k = 0; k < items.length; k++) MemorySegment.copy(items[k].nativeValue(arena), 0, m, k * 32L, 32);
        return m;
    }

    /** Beam values with an uncertainty, in the order of {@link Beam}.
     * @param kind beam kind
     * @param a0 first beam value
     * @param a1 second beam value
     * @param a2 third beam value
     * @param a3 fourth beam value
     */
    public record MeasuredBeam(int kind, Measured a0, Measured a1, Measured a2, Measured a3) {}

    /** Reactions with an uncertainty.
     * @param forceA force at support A
     * @param forceB force at support B
     * @param momentA moment at support A
     * @param momentB moment at support B
     */
    public record ReactionsU(MeasuredOut forceA, MeasuredOut forceB, MeasuredOut momentA, MeasuredOut momentB) {
        /** Lists the warnings of all outputs.
         * @return warnings */
        public java.util.List<String> warnings() { return warningsOf(forceA, forceB, momentA, momentB); }
    }

    /** Response with an uncertainty.
     * @param shear shear force
     * @param moment bending moment
     * @param slope slope
     * @param deflection deflection
     */
    public record ResponseU(MeasuredOut shear, MeasuredOut moment, MeasuredOut slope, MeasuredOut deflection) {
        /** Lists the warnings of all outputs.
         * @return warnings */
        public java.util.List<String> warnings() { return warningsOf(shear, moment, slope, deflection); }
    }

    /** Extremes with an uncertainty.
     * @param momentValue extreme moment
     * @param momentX place of the extreme moment
     * @param deflectionValue extreme deflection
     * @param deflectionX place of the extreme deflection
     */
    public record ExtremesU(MeasuredOut momentValue, MeasuredOut momentX, MeasuredOut deflectionValue, MeasuredOut deflectionX) {
        /** Lists the warnings of all outputs.
         * @return warnings */
        public java.util.List<String> warnings() { return warningsOf(momentValue, momentX, deflectionValue, deflectionX); }
    }

    private static java.util.List<String> warningsOf(MeasuredOut... outs) {
        java.util.LinkedHashSet<String> set = new java.util.LinkedHashSet<>();
        for (MeasuredOut o : outs) set.addAll(o.warnings());
        return java.util.List.copyOf(set);
    }

    /** Calls reactions with uncertain inputs.
     * @param beam beam values with standard deviations
     * @return reactions with uncertainty
     * @throws BeamsException if C rejects an input */
    public static ReactionsU reactions(MeasuredBeam beam) {
        MeasuredOut[] o = Uncertain.propagate("reactions", beam.kind(), Uncertain.join(beam));
        return new ReactionsU(o[0], o[1], o[2], o[3]);
    }

    /** Calls at with uncertain inputs.
     * @param beam beam values with standard deviations
     * @param x place
     * @param e elastic modulus
     * @param i second moment of area
     * @return response with uncertainty
     * @throws BeamsException if C rejects an input */
    public static ResponseU at(MeasuredBeam beam, Measured x, Measured e, Measured i) {
        MeasuredOut[] o = Uncertain.propagate("at", beam.kind(), Uncertain.join(beam, x, e, i));
        return new ResponseU(o[0], o[1], o[2], o[3]);
    }

    /** Calls extremes with uncertain inputs.
     * @param beam beam values with standard deviations
     * @param e elastic modulus
     * @param i second moment of area
     * @return extremes with uncertainty
     * @throws BeamsException if C rejects an input */
    public static ExtremesU extremes(MeasuredBeam beam, Measured e, Measured i) {
        MeasuredOut[] o = Uncertain.propagate("extremes", beam.kind(), Uncertain.join(beam, e, i));
        return new ExtremesU(o[0], o[1], o[2], o[3]);
    }

    /** Low level reactions: arrays and a row-major correlation matrix (null for none).
     * @param kind beam kind
     * @param values nominal values
     * @param stdDevs standard deviations
     * @param corr correlation matrix or null
     * @return the four outputs
     * @throws BeamsException if C rejects an input */
    public static MeasuredOut[] reactionsPropagate(int kind, double[] values, double[] stdDevs, double[] corr) {
        return Uncertain.propagate("reactions", kind, values, stdDevs, corr);
    }

    /** Low level at: arrays and a row-major correlation matrix (null for none).
     * @param kind beam kind
     * @param values nominal values, then x, e, i
     * @param stdDevs standard deviations
     * @param corr correlation matrix or null
     * @return the four outputs
     * @throws BeamsException if C rejects an input */
    public static MeasuredOut[] atPropagate(int kind, double[] values, double[] stdDevs, double[] corr) {
        return Uncertain.propagate("at", kind, values, stdDevs, corr);
    }

    /** Low level extremes: arrays and a row-major correlation matrix (null for none).
     * @param kind beam kind
     * @param values nominal values, then e, i
     * @param stdDevs standard deviations
     * @param corr correlation matrix or null
     * @return the four outputs
     * @throws BeamsException if C rejects an input */
    public static MeasuredOut[] extremesPropagate(int kind, double[] values, double[] stdDevs, double[] corr) {
        return Uncertain.propagate("extremes", kind, values, stdDevs, corr);
    }

    /** Low level influence line: the function name is influence_reaction_a, influence_reaction_b,
     * influence_shear, influence_moment, influence_deflection or influence_slope.
     * @param function the C function name without the prefix and the ending
     * @param values nominal values
     * @param stdDevs standard deviations
     * @param corr correlation matrix or null
     * @return the one output
     * @throws BeamsException if C rejects an input */
    public static MeasuredOut influencePropagate(String function, double[] values, double[] stdDevs, double[] corr) {
        return Uncertain.propagate(function, 0, values, stdDevs, corr)[0];
    }

    private static MeasuredOut influenceU(String fn, Measured... in) { return Uncertain.propagate(fn, 0, in)[0]; }

    /** Calls influenceReactionA with uncertain inputs.
     * @param span span
     * @param loadX load place
     * @return the result with uncertainty */
    public static MeasuredOut influenceReactionA(Measured span, Measured loadX) { return influenceU("influence_reaction_a", span, loadX); }

    /** Calls influenceReactionB with uncertain inputs.
     * @param span span
     * @param loadX load place
     * @return the result with uncertainty */
    public static MeasuredOut influenceReactionB(Measured span, Measured loadX) { return influenceU("influence_reaction_b", span, loadX); }

    /** Calls influenceShear with uncertain inputs.
     * @param span span
     * @param section section place
     * @param loadX load place
     * @return the result with uncertainty */
    public static MeasuredOut influenceShear(Measured span, Measured section, Measured loadX) { return influenceU("influence_shear", span, section, loadX); }

    /** Calls influenceMoment with uncertain inputs.
     * @param span span
     * @param section section place
     * @param loadX load place
     * @return the result with uncertainty */
    public static MeasuredOut influenceMoment(Measured span, Measured section, Measured loadX) { return influenceU("influence_moment", span, section, loadX); }

    /** Calls influenceDeflection with uncertain inputs.
     * @param span span
     * @param section section place
     * @param loadX load place
     * @param e elastic modulus
     * @param i second moment of area
     * @return the result with uncertainty */
    public static MeasuredOut influenceDeflection(Measured span, Measured section, Measured loadX, Measured e, Measured i) {
        return influenceU("influence_deflection", span, section, loadX, e, i);
    }

    /** Calls influenceSlope with uncertain inputs.
     * @param span span
     * @param section section place
     * @param loadX load place
     * @param e elastic modulus
     * @param i second moment of area
     * @return the result with uncertainty */
    public static MeasuredOut influenceSlope(Measured span, Measured section, Measured loadX, Measured e, Measured i) {
        return influenceU("influence_slope", span, section, loadX, e, i);
    }

    /** Calls reactions in caller units.
     * @param beam beam input; see the Java user page for units
     * @return computed Reactions
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Reactions reactions(Beam beam) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "reactions", false, 4, beam.nativeValue(arena));
            return new Reactions(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls at in caller units.
     * @param beam beam input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed Response
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Response at(Beam beam, double x, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "at", false, 4, beam.nativeValue(arena), x, e, i);
            return new Response(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls extremes in caller units.
     * @param beam beam input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed Extremes
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Extremes extremes(Beam beam, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "extremes", false, 4, beam.nativeValue(arena), e, i);
            return new Extremes(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls search_extremes in caller units.
     * @param beam beam input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @param couples couples input; see the Java user page for units
     * @return computed Extremes
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Extremes searchExtremes(Beam beam, double e, double i, double[] couples) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "search_extremes", false, 4, beam.nativeValue(arena), e, i, numbers(arena, couples), (long) couples.length);
            return new Extremes(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls reactions in caller units.
     * @param beam beam input; see the Java user page for units
     * @return computed ReactionsF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ReactionsF32 reactions(BeamF32 beam) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "reactions", true, 4, beam.nativeValue(arena));
            return new ReactionsF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls at in caller units.
     * @param beam beam input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed ResponseF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ResponseF32 at(BeamF32 beam, float x, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "at", true, 4, beam.nativeValue(arena), x, e, i);
            return new ResponseF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls extremes in caller units.
     * @param beam beam input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed ExtremesF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ExtremesF32 extremes(BeamF32 beam, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "extremes", true, 4, beam.nativeValue(arena), e, i);
            return new ExtremesF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls search_extremes in caller units.
     * @param beam beam input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @param couples couples input; see the Java user page for units
     * @return computed ExtremesF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ExtremesF32 searchExtremes(BeamF32 beam, float e, float i, float[] couples) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "search_extremes", true, 4, beam.nativeValue(arena), e, i, numbers(arena, couples), (long) couples.length);
            return new ExtremesF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls loaded_reactions in caller units.
     * @param beam beam input; see the Java user page for units
     * @return computed Reactions
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Reactions loadedReactions(LoadedBeam beam) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "loaded_reactions", false, 4, beam.nativeValue(arena));
            return new Reactions(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls loaded_at in caller units.
     * @param beam beam input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed Response
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Response loadedAt(LoadedBeam beam, double x, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "loaded_at", false, 4, beam.nativeValue(arena), x, e, i);
            return new Response(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls loaded_extremes in caller units.
     * @param beam beam input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed Extremes
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Extremes loadedExtremes(LoadedBeam beam, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "loaded_extremes", false, 4, beam.nativeValue(arena), e, i);
            return new Extremes(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls loaded_reactions in caller units.
     * @param beam beam input; see the Java user page for units
     * @return computed ReactionsF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ReactionsF32 loadedReactions(LoadedBeamF32 beam) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "loaded_reactions", true, 4, beam.nativeValue(arena));
            return new ReactionsF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls loaded_at in caller units.
     * @param beam beam input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed ResponseF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ResponseF32 loadedAt(LoadedBeamF32 beam, float x, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "loaded_at", true, 4, beam.nativeValue(arena), x, e, i);
            return new ResponseF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls loaded_extremes in caller units.
     * @param beam beam input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed ExtremesF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ExtremesF32 loadedExtremes(LoadedBeamF32 beam, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "loaded_extremes", true, 4, beam.nativeValue(arena), e, i);
            return new ExtremesF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls influence_reaction_a in caller units.
     * @param span span input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed double
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static double influenceReactionA(double span, double loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_reaction_a", false, 1, span, loadX);
            return v[0];
        }
    }

    /** Calls influence_reaction_b in caller units.
     * @param span span input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed double
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static double influenceReactionB(double span, double loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_reaction_b", false, 1, span, loadX);
            return v[0];
        }
    }

    /** Calls influence_shear in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed double
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static double influenceShear(double span, double section, double loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_shear", false, 1, span, section, loadX);
            return v[0];
        }
    }

    /** Calls influence_moment in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed double
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static double influenceMoment(double span, double section, double loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_moment", false, 1, span, section, loadX);
            return v[0];
        }
    }

    /** Calls influence_reaction_a in caller units.
     * @param span span input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed float
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static float influenceReactionA(float span, float loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_reaction_a", true, 1, span, loadX);
            return (float) v[0];
        }
    }

    /** Calls influence_reaction_b in caller units.
     * @param span span input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed float
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static float influenceReactionB(float span, float loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_reaction_b", true, 1, span, loadX);
            return (float) v[0];
        }
    }

    /** Calls influence_shear in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed float
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static float influenceShear(float span, float section, float loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_shear", true, 1, span, section, loadX);
            return (float) v[0];
        }
    }

    /** Calls influence_moment in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @return computed float
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static float influenceMoment(float span, float section, float loadX) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_moment", true, 1, span, section, loadX);
            return (float) v[0];
        }
    }

    /** Calls stiffness_solve in caller units.
     * @param spans spans input; see the Java user page for units
     * @param supports supports input; see the Java user page for units
     * @return computed SpanSolution[]
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static SpanSolution[] stiffnessSolve(StiffnessSpan[] spans, int[] supports) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "stiffness_solve", false, spans.length * 8, nativeArray(arena, spans), (long) spans.length, nodes(arena, supports), (long) supports.length);
            SpanSolution[] result = new SpanSolution[spans.length];
            for (int k = 0; k < result.length; k++) {
                int offset = k * 8;
                result[k] = new SpanSolution(v[offset + 0], v[offset + 1], v[offset + 2], v[offset + 3], v[offset + 4], v[offset + 5], v[offset + 6], v[offset + 7]);
            }
            return result;
        }
    }

    /** Calls stiffness_at in caller units.
     * @param spans spans input; see the Java user page for units
     * @param supports supports input; see the Java user page for units
     * @param span span input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @return computed Response
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Response stiffnessAt(StiffnessSpan[] spans, int[] supports, long span, double x) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "stiffness_at", false, 4, nativeArray(arena, spans), (long) spans.length, nodes(arena, supports), (long) supports.length, span, x);
            return new Response(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls stiffness_solve in caller units.
     * @param spans spans input; see the Java user page for units
     * @param supports supports input; see the Java user page for units
     * @return computed SpanSolutionF32[]
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static SpanSolutionF32[] stiffnessSolve(StiffnessSpanF32[] spans, int[] supports) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "stiffness_solve", true, spans.length * 8, nativeArray(arena, spans), (long) spans.length, nodes(arena, supports), (long) supports.length);
            SpanSolutionF32[] result = new SpanSolutionF32[spans.length];
            for (int k = 0; k < result.length; k++) {
                int offset = k * 8;
                result[k] = new SpanSolutionF32((float) v[offset + 0], (float) v[offset + 1], (float) v[offset + 2], (float) v[offset + 3], (float) v[offset + 4], (float) v[offset + 5], (float) v[offset + 6], (float) v[offset + 7]);
            }
            return result;
        }
    }

    /** Calls stiffness_at in caller units.
     * @param spans spans input; see the Java user page for units
     * @param supports supports input; see the Java user page for units
     * @param span span input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @return computed ResponseF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ResponseF32 stiffnessAt(StiffnessSpanF32[] spans, int[] supports, long span, float x) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "stiffness_at", true, 4, nativeArray(arena, spans), (long) spans.length, nodes(arena, supports), (long) supports.length, span, x);
            return new ResponseF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls moving_max_moment_at in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param axles axles input; see the Java user page for units
     * @param spacings spacings input; see the Java user page for units
     * @return computed MovingMoment
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static MovingMoment movingMaxMomentAt(double span, double section, double[] axles, double[] spacings) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "moving_max_moment_at", false, 3, span, section, numbers(arena, axles), (long) axles.length, numbers(arena, spacings), (long) spacings.length);
            return new MovingMoment(v[0], v[1], v[2]);
        }
    }

    /** Calls moving_max_moment in caller units.
     * @param span span input; see the Java user page for units
     * @param axles axles input; see the Java user page for units
     * @param spacings spacings input; see the Java user page for units
     * @return computed MovingMoment
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static MovingMoment movingMaxMoment(double span, double[] axles, double[] spacings) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "moving_max_moment", false, 3, span, numbers(arena, axles), (long) axles.length, numbers(arena, spacings), (long) spacings.length);
            return new MovingMoment(v[0], v[1], v[2]);
        }
    }

    /** Calls moving_max_moment_at in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param axles axles input; see the Java user page for units
     * @param spacings spacings input; see the Java user page for units
     * @return computed MovingMomentF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static MovingMomentF32 movingMaxMomentAt(float span, float section, float[] axles, float[] spacings) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "moving_max_moment_at", true, 3, span, section, numbers(arena, axles), (long) axles.length, numbers(arena, spacings), (long) spacings.length);
            return new MovingMomentF32((float) v[0], (float) v[1], (float) v[2]);
        }
    }

    /** Calls moving_max_moment in caller units.
     * @param span span input; see the Java user page for units
     * @param axles axles input; see the Java user page for units
     * @param spacings spacings input; see the Java user page for units
     * @return computed MovingMomentF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static MovingMomentF32 movingMaxMoment(float span, float[] axles, float[] spacings) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "moving_max_moment", true, 3, span, numbers(arena, axles), (long) axles.length, numbers(arena, spacings), (long) spacings.length);
            return new MovingMomentF32((float) v[0], (float) v[1], (float) v[2]);
        }
    }

    /** Calls continuous_span_ends in caller units.
     * @param spans spans input; see the Java user page for units
     * @return computed SpanEnds[]
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static SpanEnds[] continuousSpanEnds(SpanLoad[] spans) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "continuous_span_ends", false, spans.length * 4, nativeArray(arena, spans), (long) spans.length);
            SpanEnds[] result = new SpanEnds[spans.length];
            for (int k = 0; k < result.length; k++) {
                int offset = k * 4;
                result[k] = new SpanEnds(v[offset + 0], v[offset + 1], v[offset + 2], v[offset + 3]);
            }
            return result;
        }
    }

    /** Calls continuous_at in caller units.
     * @param spans spans input; see the Java user page for units
     * @param span span input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed Response
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Response continuousAt(SpanLoad[] spans, long span, double x, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "continuous_at", false, 4, nativeArray(arena, spans), (long) spans.length, span, x, e, i);
            return new Response(v[0], v[1], v[2], v[3]);
        }
    }

    /** Calls continuous_span_ends in caller units.
     * @param spans spans input; see the Java user page for units
     * @return computed SpanEndsF32[]
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static SpanEndsF32[] continuousSpanEnds(SpanLoadF32[] spans) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "continuous_span_ends", true, spans.length * 4, nativeArray(arena, spans), (long) spans.length);
            SpanEndsF32[] result = new SpanEndsF32[spans.length];
            for (int k = 0; k < result.length; k++) {
                int offset = k * 4;
                result[k] = new SpanEndsF32((float) v[offset + 0], (float) v[offset + 1], (float) v[offset + 2], (float) v[offset + 3]);
            }
            return result;
        }
    }

    /** Calls continuous_at in caller units.
     * @param spans spans input; see the Java user page for units
     * @param span span input; see the Java user page for units
     * @param x x input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed ResponseF32
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ResponseF32 continuousAt(SpanLoadF32[] spans, long span, float x, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "continuous_at", true, 4, nativeArray(arena, spans), (long) spans.length, span, x, e, i);
            return new ResponseF32((float) v[0], (float) v[1], (float) v[2], (float) v[3]);
        }
    }

    /** Calls influence_deflection in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed double
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static double influenceDeflection(double span, double section, double loadX, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_deflection", false, 1, span, section, loadX, e, i);
            return v[0];
        }
    }

    /** Calls influence_slope in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed double
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static double influenceSlope(double span, double section, double loadX, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_slope", false, 1, span, section, loadX, e, i);
            return v[0];
        }
    }

    /** Calls continuous_extremes in caller units.
     * @param spans spans input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed Extremes[]
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static Extremes[] continuousExtremes(SpanLoad[] spans, double e, double i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "continuous_extremes", false, spans.length * 4, nativeArray(arena, spans), (long) spans.length, e, i);
            Extremes[] result = new Extremes[spans.length];
            for (int k = 0; k < result.length; k++) {
                int offset = k * 4;
                result[k] = new Extremes(v[offset + 0], v[offset + 1], v[offset + 2], v[offset + 3]);
            }
            return result;
        }
    }

    /** Calls influence_deflection in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed float
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static float influenceDeflection(float span, float section, float loadX, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_deflection", true, 1, span, section, loadX, e, i);
            return (float) v[0];
        }
    }

    /** Calls influence_slope in caller units.
     * @param span span input; see the Java user page for units
     * @param section section input; see the Java user page for units
     * @param loadX loadX input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed float
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static float influenceSlope(float span, float section, float loadX, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "influence_slope", true, 1, span, section, loadX, e, i);
            return (float) v[0];
        }
    }

    /** Calls continuous_extremes in caller units.
     * @param spans spans input; see the Java user page for units
     * @param e e input; see the Java user page for units
     * @param i i input; see the Java user page for units
     * @return computed ExtremesF32[]
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static ExtremesF32[] continuousExtremes(SpanLoadF32[] spans, float e, float i) {
        try (Arena arena = Arena.ofConfined()) {
            double[] v = call(arena, "continuous_extremes", true, spans.length * 4, nativeArray(arena, spans), (long) spans.length, e, i);
            ExtremesF32[] result = new ExtremesF32[spans.length];
            for (int k = 0; k < result.length; k++) {
                int offset = k * 4;
                result[k] = new ExtremesF32((float) v[offset + 0], (float) v[offset + 1], (float) v[offset + 2], (float) v[offset + 3]);
            }
            return result;
        }
    }

    /** Decodes an error code.
     * @param code C code
     * @return error kind */
    public static BeamsException.Kind errorKind(int code) {
        return BeamsException.Kind.fromCode((Integer) invoke("error_kind", ValueLayout.JAVA_INT, code));
    }
    /** Gets the name of a code's kind.
     * @param code C code
     * @return kind name */
    public static String errorKindName(int code) { return string("error_kind_name", code); }
    /** Gets a status name.
     * @param status C kind
     * @return status name */
    public static String statusName(int status) { return string("status_name", status); }
    /** Gets a beam kind name.
     * @param kind beam kind
     * @return name */
    public static String kindName(int kind) { return string("kind_name", kind); }
    /** Gets the native version.
     * @return version */
    public static String version() { return string("version"); }
    @SuppressWarnings("restricted") // The C header guarantees static, null-terminated name strings.
    private static String string(String name, Object... args) {
        MemorySegment address = (MemorySegment) invoke(name, ValueLayout.ADDRESS, args);
        return address.reinterpret(256).getString(0);
    }
    /** Case of {@link #beamCheck}: simple span with a point load at a. */
    public static final int CASE_SIMPLE_POINT = 0;
    /** Case of {@link #beamCheck}: simple span with a uniform load. */
    public static final int CASE_SIMPLE_UNIFORM = 1;
    /** Case of {@link #beamCheck}: cantilever with a point load at a. */
    public static final int CASE_CANTILEVER_POINT = 2;
    /** Case of {@link #beamCheck}: cantilever with a uniform load. */
    public static final int CASE_CANTILEVER_UNIFORM = 3;
    /** Case of {@link #beamCheck}: fixed-fixed span with a point load at a. */
    public static final int CASE_FIXED_POINT = 4;
    /** Case of {@link #beamCheck}: fixed-fixed span with a uniform load. */
    public static final int CASE_FIXED_UNIFORM = 5;
    /** Case of {@link #beamCheck}: propped cantilever with a point load at a. */
    public static final int CASE_PROPPED_POINT = 6;
    /** Case of {@link #beamCheck}: propped cantilever with a uniform load. */
    public static final int CASE_PROPPED_UNIFORM = 7;

    /** The whole check of one beam, in caller units.
     * @param forceA force at support A
     * @param forceB force at support B
     * @param momentA moment at support A
     * @param momentB moment at support B
     * @param largestShear largest shear force
     * @param momentValue largest bending moment
     * @param momentX position of the largest bending moment
     * @param deflectionValue largest deflection
     * @param deflectionX position of the largest deflection
     * @param stress largest bending stress
     * @param spanRatio span divided by the largest deflection; empty when the deflection is 0
     */
    public record BeamCheck(double forceA, double forceB, double momentA, double momentB, double largestShear,
            double momentValue, double momentX, double deflectionValue, double deflectionX, double stress,
            java.util.OptionalDouble spanRatio) {
    }

    /** The whole check of one beam, single precision.
     * @param forceA force at support A
     * @param forceB force at support B
     * @param momentA moment at support A
     * @param momentB moment at support B
     * @param largestShear largest shear force
     * @param momentValue largest bending moment
     * @param momentX position of the largest bending moment
     * @param deflectionValue largest deflection
     * @param deflectionX position of the largest deflection
     * @param stress largest bending stress
     * @param spanRatio span divided by the largest deflection; empty when the deflection is 0
     */
    public record BeamCheckF32(float forceA, float forceB, float momentA, float momentB, float largestShear,
            float momentValue, float momentX, float deflectionValue, float deflectionX, float stress,
            java.util.OptionalDouble spanRatio) {
    }

    /** Checks one beam: reactions, largest shear, extremes, stress and span ratio in one call.
     * @param length span length
     * @param caseKind one of the CASE_ constants
     * @param a force position (ignored for a uniform case)
     * @param load point force p, or uniform load w
     * @param e modulus of elasticity
     * @param i second moment of area
     * @param extremeFibre distance from the neutral axis to the outer fibre
     * @return the whole check
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static BeamCheck beamCheck(double length, int caseKind, double a, double load, double e, double i, double extremeFibre) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(96, 8);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (Integer) invoke("beam_check", ValueLayout.JAVA_INT, length, caseKind, a, load, e, i, extremeFibre, out, detail);
            if (code != 0) throw new BeamsException(detail);
            double[] v = new double[11];
            for (int k = 0; k < 11; k++) v[k] = out.get(ValueLayout.JAVA_DOUBLE, k * 8L);
            boolean has = out.get(ValueLayout.JAVA_INT, 88) != 0;
            return new BeamCheck(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9],
                has ? java.util.OptionalDouble.of(v[10]) : java.util.OptionalDouble.empty());
        }
    }

    /** Checks one beam in single precision.
     * @param length span length
     * @param caseKind one of the CASE_ constants
     * @param a force position (ignored for a uniform case)
     * @param load point force p, or uniform load w
     * @param e modulus of elasticity
     * @param i second moment of area
     * @param extremeFibre distance from the neutral axis to the outer fibre
     * @return the whole check
     * @throws BeamsException if C rejects an input or cannot compute a finite result
     */
    public static BeamCheckF32 beamCheck(float length, int caseKind, float a, float load, float e, float i, float extremeFibre) {
        try (Arena arena = Arena.ofConfined()) {
            MemorySegment out = arena.allocate(48, 4);
            MemorySegment detail = arena.allocate(208, 8);
            int code = (Integer) invoke("beam_check_f32", ValueLayout.JAVA_INT, length, caseKind, a, load, e, i, extremeFibre, out, detail);
            if (code != 0) throw new BeamsException(detail);
            float[] v = new float[11];
            for (int k = 0; k < 11; k++) v[k] = out.get(ValueLayout.JAVA_FLOAT, k * 4L);
            boolean has = out.get(ValueLayout.JAVA_INT, 44) != 0;
            return new BeamCheckF32(v[0], v[1], v[2], v[3], v[4], v[5], v[6], v[7], v[8], v[9],
                has ? java.util.OptionalDouble.of(v[10]) : java.util.OptionalDouble.empty());
        }
    }
}
