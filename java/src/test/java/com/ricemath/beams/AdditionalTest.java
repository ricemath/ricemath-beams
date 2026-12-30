package com.ricemath.beams;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.regex.Pattern;

/** C-reference and stiffness replay for functions without general fixture rows. */
public final class AdditionalTest {
    private AdditionalTest() {}
    private static void compare(List<Double> got, List<String> expected) {
        var bits = got.stream().map(v -> String.format("%016x", Double.doubleToRawLongBits(v))).toList();
        if (!bits.equals(expected)) throw new AssertionError(bits + " != " + expected);
    }
    /** Compares C-reference and Rust stiffness results. @param args reference and stiffness files
     * @throws Exception on malformed results or failed calls
     */
    public static void main(String[] args) throws Exception {
        var actual = new ArrayList<Double>();
        var stiffness = Files.readString(Path.of(args[1]));
        for (boolean single : new boolean[] {false, true}) {
            ReplayTest.flatten(ReplayTest.call("influenceDeflection", ReplayTest.scalar(10, single), ReplayTest.scalar(2.5, single), ReplayTest.scalar(4, single), ReplayTest.scalar(2, single), ReplayTest.scalar(3, single)), actual);
            ReplayTest.flatten(ReplayTest.call("influenceSlope", ReplayTest.scalar(10, single), ReplayTest.scalar(2.5, single), ReplayTest.scalar(4, single), ReplayTest.scalar(2, single), ReplayTest.scalar(3, single)), actual);
            Object spans = ReplayTest.array("SpanLoad", single, List.of(
                ReplayTest.record("SpanLoad", single, 4, 3, 0, 0), ReplayTest.record("SpanLoad", single, 5, 2, 1, 2)));
            ReplayTest.flatten(ReplayTest.call("continuousExtremes", spans, ReplayTest.scalar(2, single), ReplayTest.scalar(3, single)), actual);
            Object loads = ReplayTest.array("Load", single, List.of(ReplayTest.record("Load", single, 0, 1.3, 7.1, 0, 0)));
            Object stiffSpans = ReplayTest.array("StiffnessSpan", single, List.of(
                ReplayTest.record("StiffnessSpan", single, 4, 2.1, 3, loads),
                ReplayTest.record("StiffnessSpan", single, 5.3, 2.1, 3, loads)));
            int[] nodes = {2, 1, 0};
            var solutions = new ArrayList<Double>();
            ReplayTest.flatten(ReplayTest.call("stiffnessSolve", stiffSpans, nodes), solutions);
            ReplayTest.flatten(ReplayTest.call("stiffnessAt", stiffSpans, nodes, 1L, ReplayTest.scalar(2, single)), solutions);
            var matcher = Pattern.compile("\"" + (single ? "f32" : "f64") + "\":\\[(.*?)\\]").matcher(stiffness);
            if (!matcher.find()) throw new AssertionError(stiffness);
            var hex = Pattern.compile("[0-9a-f]{16}").matcher(matcher.group(1));
            var expected = new ArrayList<String>();
            while (hex.find()) expected.add(hex.group());
            compare(solutions, expected);
        }
        compare(actual, Files.readAllLines(Path.of(args[0])));
        System.out.println("Java additional: C and stiffness results agree in both precisions");
    }
}
