package com.ricemath.beams;

import java.util.ArrayList;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.concurrent.TimeUnit;

/** Error detail, bounded searches, immutable inputs and concurrent native calls. */
public final class RuntimeTest {
    private RuntimeTest() {}
    private static void require(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }
    private static void errors() {
        try {
            Beams.influenceReactionA(1.0, -1.0);
            throw new AssertionError("Invalid input accepted");
        } catch (BeamsException ex) {
            require(ex.kind() == BeamsException.Kind.INVALID_INPUT, ex.toString());
            require(ex.detail().field().equals("load_x"), ex.toString());
            require(!ex.detail().reason().isEmpty(), ex.toString());
            require(ex.getMessage().contains("INVALID_INPUT") && ex.getMessage().contains("load_x"), ex.toString());
        }
        try {
            Beams.movingMaxMoment(4.0, new double[] {1, 2}, new double[0]);
            throw new AssertionError("Wrong length accepted");
        } catch (BeamsException ex) {
            require(ex.kind() == BeamsException.Kind.LENGTH_MISMATCH, ex.toString());
            require((ex.detail().set() & 3) == 3 && ex.detail().expected() == 1 && ex.detail().found() == 0, ex.toString());
        }
        try {
            Beams.continuousSpanEnds(new Beams.SpanLoad[0]);
            throw new AssertionError("Empty spans accepted");
        } catch (BeamsException ex) {
            require(ex.kind() == BeamsException.Kind.INVALID_INPUT, ex.toString());
        }
        require(Beams.influenceReactionA(1.0, 0.0) == 1.0, "Process continues after errors");
    }
    private static void wholeCheck() {
        var c = Beams.beamCheck(6.0, Beams.CASE_SIMPLE_UNIFORM, 0.0, 10000.0, 210e9, 8.356e-5, 0.15);
        require(Math.abs(c.forceA() - 30000.0) < 1e-6 && Math.abs(c.momentValue() - 45000.0) < 1e-6, c.toString());
        require(c.spanRatio().isPresent() && Math.abs(c.spanRatio().getAsDouble() - 623.914666667) < 1e-6, c.toString());
        var f = Beams.beamCheck(2.0f, Beams.CASE_CANTILEVER_POINT, 2.0f, 5000.0f, 11e9f, 6.6666667e-5f, 0.1f);
        require(Math.abs(f.momentA() + 10000.0f) < 1.0f, f.toString());
        try {
            Beams.beamCheck(6.0, Beams.CASE_SIMPLE_UNIFORM, 0.0, 10000.0, 210e9, 8.356e-5, -0.15);
            throw new AssertionError("Invalid input accepted");
        } catch (BeamsException ex) {
            require(ex.detail().field().equals("extreme_fibre"), ex.toString());
        }
    }
    private static String sample(int n) {
        var beam = new Beams.Beam(1, 6 + n, 10, 0, 0);
        var single = new Beams.BeamF32(1, 6 + n, 10, 0, 0);
        var load = new Beams.Load(0, 1, 7, 0, 0);
        var loaded = new Beams.LoadedBeam(6 + n, 0, new Beams.Load[] {load});
        return Beams.at(beam, 1, 210e6, 8e-5).toString()
            + Beams.searchExtremes(beam, 210e6, 8e-5, new double[0])
            + Beams.searchExtremes(single, 210e6f, 8e-5f, new float[0])
            + Beams.loadedAt(loaded, 1, 210e6, 8e-5) + Beams.loadedExtremes(loaded, 210e6, 8e-5)
            + Beams.version() + Beams.kindName(n % 17);
    }
    /** Runs error and four-thread tests. @param args unused
     * @throws Exception on a failed worker
     */
    public static void main(String[] args) throws Exception {
        errors();
        wholeCheck();
        var loads = new Beams.Load[] {new Beams.Load(0, 1, 7, 0, 0)};
        var beam = new Beams.LoadedBeam(6, 0, loads);
        loads[0] = null;
        beam.loads()[0] = null;
        require(Beams.loadedReactions(beam).forceA() > 0, "Record owns its input array");
        require(Beams.errorKind(-1) == BeamsException.Kind.UNKNOWN_ERROR, "Unknown kind decoding");
        require(Beams.errorKind(257) == BeamsException.Kind.INVALID_INPUT, "Kind decoding");
        require(Beams.errorKindName(257).equals("invalid_input"), "Error name");
        require(Beams.statusName(2).equals("length_mismatch"), "Status name");
        String[] baseline = new String[4];
        for (int k = 0; k < 4; k++) baseline[k] = sample(k);
        try (var pool = Executors.newFixedThreadPool(4)) {
            var jobs = new ArrayList<Callable<Void>>();
            for (int k = 0; k < 4; k++) {
                final int index = k;
                jobs.add(() -> {
                    for (int repeat = 0; repeat < 20; repeat++) {
                        require(sample(index).equals(baseline[index]), "Concurrent result differs");
                        errors();
                    }
                    return null;
                });
            }
            for (var future : pool.invokeAll(jobs, 20, TimeUnit.SECONDS)) future.get();
        }
        System.out.println("Java runtime: errors retain detail, immutable loads, four threads agree");
    }
}
