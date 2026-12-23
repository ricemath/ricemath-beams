package com.ricemath.beams;

import java.lang.foreign.Arena;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Calls of the C functions with the ending _propagate. */
final class Uncertain {
    private Uncertain() {}
    private static final System.Logger LOG = System.getLogger("com.ricemath.beams");
    private static final int[] KIND_ARGS = {3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3};
    private static final String[] BEAM_NAMES = {"a0", "a1", "a2", "a3"};

    static String[] names(String fn, int kind) {
        switch (fn) {
            case "influence_reaction_a", "influence_reaction_b": return new String[] {"span", "load_x"};
            case "influence_shear", "influence_moment": return new String[] {"span", "section", "load_x"};
            case "influence_deflection", "influence_slope": return new String[] {"span", "section", "load_x", "e", "i"};
            default:
        }
        if (kind < 0 || kind >= KIND_ARGS.length) {
            throw new BeamsException(BeamsException.Kind.INVALID_INPUT, "kind", "unknown beam kind");
        }
        String[] extra = switch (fn) {
            case "reactions" -> new String[0];
            case "at" -> new String[] {"x", "e", "i"};
            default -> new String[] {"e", "i"};
        };
        String[] r = new String[KIND_ARGS[kind] + extra.length];
        System.arraycopy(BEAM_NAMES, 0, r, 0, KIND_ARGS[kind]);
        System.arraycopy(extra, 0, r, KIND_ARGS[kind], extra.length);
        return r;
    }

    static MeasuredOut[] propagate(String fn, int kind, double[] v, double[] s, double[] corr) {
        String[] names = names(fn, kind);
        int n = names.length;
        if (v.length != n || s.length != n || (corr != null && corr.length != n * n)) {
            throw new BeamsException(BeamsException.Kind.LENGTH_MISMATCH, "values",
                "expected " + n + " values, " + n + " std_devs and n*n corr");
        }
        for (double d : s) {
            if (!(d >= 0.0) || Double.isInfinite(d)) {
                throw new BeamsException(BeamsException.Kind.INVALID_INPUT, "std_dev", "must be finite and not negative");
            }
        }
        boolean beam = fn.equals("reactions") || fn.equals("at") || fn.equals("extremes");
        int outs = beam ? 4 : 1;
        try (Arena a = Arena.ofConfined()) {
            MemorySegment vs = a.allocateFrom(ValueLayout.JAVA_DOUBLE, v);
            MemorySegment ss = a.allocateFrom(ValueLayout.JAVA_DOUBLE, s);
            MemorySegment cs = corr == null ? MemorySegment.NULL : a.allocateFrom(ValueLayout.JAVA_DOUBLE, corr);
            MemorySegment ov = a.allocate(8L * outs, 8);
            MemorySegment os = a.allocate(8L * outs, 8);
            MemorySegment on = a.allocate(4L * outs, 4);
            MemorySegment og = a.allocate(8L * outs * n, 8);
            MemorySegment detail = a.allocate(208, 8);
            Object[] args = beam
                ? new Object[] {kind, vs, ss, cs, ov, os, on, og, detail}
                : new Object[] {vs, ss, cs, ov, os, on, og, detail};
            int code = (Integer) Beams.invoke(fn + "_propagate", ValueLayout.JAVA_INT, args);
            if (code != 0) throw new BeamsException(detail);
            MeasuredOut[] result = new MeasuredOut[outs];
            boolean warned = false;
            for (int k = 0; k < outs; k++) {
                double[] g = new double[n];
                for (int j = 0; j < n; j++) g[j] = og.getAtIndex(ValueLayout.JAVA_DOUBLE, (long) k * n + j);
                int note = on.getAtIndex(ValueLayout.JAVA_INT, k);
                int what = note & 255;
                int pos = (note >> 8) - 1;
                String who = pos >= 0 && pos < n ? names[pos] : "input";
                List<String> warnings = new ArrayList<>();
                String reason = null;
                if (what == 1) warnings.add("near_limit: " + who);
                if (what == 2) reason = "jump within 2 standard deviations of input " + who;
                warned |= !warnings.isEmpty();
                result[k] = new MeasuredOut(ov.getAtIndex(ValueLayout.JAVA_DOUBLE, k),
                    os.getAtIndex(ValueLayout.JAVA_DOUBLE, k), g, warnings, reason);
            }
            if (warned) LOG.log(System.Logger.Level.WARNING, "near_limit in " + fn + ": " + Arrays.toString(result));
            return result;
        }
    }

    static MeasuredOut[] propagate(String fn, int kind, Measured[] in) {
        double[] v = new double[in.length];
        double[] s = new double[in.length];
        for (int k = 0; k < in.length; k++) { v[k] = in[k].value(); s[k] = in[k].stdDev(); }
        return propagate(fn, kind, v, s, null);
    }

    static Measured[] join(Beams.MeasuredBeam b, Measured... more) {
        if (b.kind() < 0 || b.kind() >= KIND_ARGS.length) {
            throw new BeamsException(BeamsException.Kind.INVALID_INPUT, "kind", "unknown beam kind");
        }
        int n = KIND_ARGS[b.kind()];
        Measured[] all = new Measured[n + more.length];
        Measured[] a = {b.a0(), b.a1(), b.a2(), b.a3()};
        System.arraycopy(a, 0, all, 0, n);
        System.arraycopy(more, 0, all, n, more.length);
        return all;
    }
}
