package com.ricemath.beams;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;
import java.util.Map;

/** Replays tests/data/uncertain_reference.tsv through the uncertain methods and checks the edge cases. */
public final class UncertainTest {
    private UncertainTest() {}
    private static final Map<String, Integer> KINDS = Map.of("simple_point", 0, "simple_uniform", 1,
        "simple_triangular", 3, "cantilever_point", 6, "cantilever_uniform", 7, "cantilever_end_couple", 8,
        "cantilever_triangular", 10, "fixed_uniform", 12, "propped_uniform", 14);
    private static final int[] KIND_ARGS = {3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3};
    private static final List<String> OUTS = List.of("force_a", "force_b", "moment_a", "moment_b", "shear", "moment",
        "slope", "deflection", "moment_x", "deflection_x");

    private static void check(boolean ok, String what) { if (!ok) throw new AssertionError(what); }
    private static boolean close(double a, double b) {
        return Math.abs(a - b) <= 1e-9 * Math.max(Math.abs(a), Math.abs(b)) + 1e-13;
    }
    private static double[] list(String t) { return Arrays.stream(t.split(",")).mapToDouble(Double::parseDouble).toArray(); }

    private static void expectError(Runnable r, String text) {
        try { r.run(); } catch (BeamsException ex) {
            check(ex.getMessage().contains(text), "message " + ex.getMessage());
            return;
        }
        throw new AssertionError("no error for " + text);
    }

    private static void ambiguity() {
        // Plain calls with double and float arguments compile without a cast and keep their result types.
        double d = Beams.influenceReactionA(4.0, 2.0);
        float f = Beams.influenceReactionA(4.0f, 2.0f);
        double w = Beams.influenceReactionA(4.0f, 2.0);
        check(d == 0.5 && f == 0.5f && w == 0.5, "plain values");
        Beams.Reactions r = Beams.reactions(new Beams.Beam(0, 4.0, 2.0, 10.0, 0.0));
        Beams.Response p = Beams.at(new Beams.Beam(0, 4.0, 2.0, 10.0, 0.0), 1.0, 1.0, 1.0);
        Beams.ResponseF32 q = Beams.at(new Beams.BeamF32(0, 4.0f, 2.0f, 10.0f, 0.0f), 1.0f, 1.0f, 1.0f);
        check(r.forceA() == 5.0 && p.shear() == 5.0 && q.shear() == 5.0f, "plain beams");
    }

    private static void replay(Path file) throws Exception {
        int count = 0;
        for (String row : Files.readAllLines(file)) {
            if (row.startsWith("#")) continue;
            String[] c = row.split("\t");
            String[] names = c[0].split(":");
            double[] v = list(c[1]);
            double[] s = list(c[2]);
            double[] corr = c[3].equals("none") ? null : list(c[3]);
            double[] grad = list(c[4]);
            double std = Double.parseDouble(c[5]);
            MeasuredOut out;
            double plain = Double.NaN;
            if (names[0].startsWith("influence")) {
                out = Beams.influencePropagate(names[0], v, s, corr);
            } else {
                int kind = KINDS.get(names[0]);
                int n = KIND_ARGS[kind];
                MeasuredOut[] all = switch (names[1]) {
                    case "reactions" -> Beams.reactionsPropagate(kind, v, s, corr);
                    case "at" -> Beams.atPropagate(kind, v, s, corr);
                    default -> Beams.extremesPropagate(kind, v, s, corr);
                };
                int pos = OUTS.indexOf(names[2]);
                int index = switch (names[1]) {
                    case "reactions" -> pos;
                    case "at" -> pos - 4;
                    default -> names[2].equals("moment") ? 0 : names[2].equals("moment_x") ? 1
                        : names[2].equals("deflection") ? 2 : 3;
                };
                out = all[index];
                double[] a = Arrays.copyOf(Arrays.copyOf(v, n), 4);
                Beams.Beam beam = new Beams.Beam(kind, a[0], a[1], a[2], a[3]);
                plain = switch (names[1]) {
                    case "reactions" -> {
                        Beams.Reactions r = Beams.reactions(beam);
                        yield new double[] {r.forceA(), r.forceB(), r.momentA(), r.momentB()}[index];
                    }
                    case "at" -> {
                        Beams.Response r = Beams.at(beam, v[n], v[n + 1], v[n + 2]);
                        yield new double[] {r.shear(), r.moment(), r.slope(), r.deflection()}[index];
                    }
                    default -> {
                        Beams.Extremes r = Beams.extremes(beam, v[n], v[n + 1]);
                        yield new double[] {r.momentValue(), r.momentX(), r.deflectionValue(), r.deflectionX()}[index];
                    }
                };
                check(Double.doubleToRawLongBits(out.value()) == Double.doubleToRawLongBits(plain), "value bits " + row);
            }
            check(close(out.stdDev(), std), "std_dev " + row);
            double[] g = out.gradient();
            for (int j = 0; j < g.length; j++) check(close(g[j], s[j] == 0.0 ? 0.0 : grad[j]), "gradient " + j + " " + row);
            count++;
        }
        check(count == 360, "row count " + count);
    }

    private static void overloads() {
        var beam = new Beams.MeasuredBeam(0, new Measured(4.0, 0.001), new Measured(1.7, 0.002),
            new Measured(8.0, 0.003), Measured.exact(0.0));
        Beams.ReactionsU r = Beams.reactions(beam);
        check(close(r.forceA().stdDev(), 0.00443825697768842582822419454048591380061672658606), "forceA std_dev");
        check(r.forceA().value() == Beams.reactions(new Beams.Beam(0, 4.0, 1.7, 8.0, 0.0)).forceA(), "forceA bits");
        check(r.warnings().isEmpty() && r.forceA().isAvailable(), "no warning");
        MeasuredOut m = Beams.influenceReactionA(new Measured(4.0, 0.001), new Measured(2.0, 0.002));
        check(close(m.stdDev(), 0.000515388203202207568727676231996759628143399903172), "influence std_dev");
        check(Beams.influenceReactionA(Measured.exact(4.0), Measured.exact(2.0)).stdDev() == 0.0, "exact gives 0");
    }

    private static void errors() {
        expectError(() -> new Measured(1.0, -1.0), "std_dev");
        expectError(() -> new Measured(1.0, Double.NaN), "std_dev");
        expectError(() -> new Measured(1.0, Double.POSITIVE_INFINITY), "std_dev");
        expectError(() -> Beams.influenceReactionA(new Measured(4.0, 0.1), new Measured(-1.0, 0.1)), "load_x");
        expectError(() -> Beams.influencePropagate("influence_reaction_a", new double[] {4.0, 2.0}, new double[] {1.0}, null), "values");
        // load_x within 2 std_dev of the end of the beam: the result comes with a near_limit warning.
        MeasuredOut near = Beams.influenceReactionA(new Measured(4.0, 0.001), new Measured(3.999, 0.001));
        check(near.warnings().stream().anyMatch(w -> w.contains("near_limit") && w.contains("load_x")), "near_limit " + near);
        check(near.toString().contains("near_limit"), "toString shows the warning");
        // A jump: the output is unavailable and reading it throws; isAvailable tests it.
        MeasuredOut jump = new MeasuredOut(1.0, 1.0, new double[] {1.0}, List.of(), "jump near x");
        check(!jump.isAvailable(), "unavailable");
        expectError(jump::value, "jump near x");
    }

    /** Runs the tests. @param args path of tests/data/uncertain_reference.tsv
     * @throws Exception on a failed check
     */
    public static void main(String[] args) throws Exception {
        ambiguity();
        replay(Path.of(args[0]));
        overloads();
        errors();
        System.out.println("Uncertain test: all checks pass");
    }
}
