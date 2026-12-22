package com.ricemath.beams;

import java.lang.reflect.Array;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.RecordComponent;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.Arrays;
import java.util.List;

/** Given native fixture results, Java calls reproduce every result bit and error kind. */
public final class ReplayTest {
    private ReplayTest() {}
    private static final List<String> BEAMS = List.of("simple_point", "simple_uniform", "simple_partial_uniform",
        "simple_triangular", "simple_couple", "simple_end_moments", "cantilever_point", "cantilever_uniform",
        "cantilever_end_couple", "cantilever_partial_uniform", "cantilever_triangular", "fixed_point",
        "fixed_uniform", "propped_point", "propped_uniform", "overhang_point", "overhang_uniform");

    static String camel(String name) {
        var words = name.split("_");
        var result = new StringBuilder(words[0]);
        for (int k = 1; k < words.length; k++) result.append(Character.toUpperCase(words[k].charAt(0))).append(words[k].substring(1));
        return result.toString();
    }
    static Object scalar(double x, boolean single) {
        if (single) return Float.valueOf((float) x);
        return Double.valueOf(x);
    }
    static Object record(String name, boolean single, Object... args) throws Exception {
        Class<?> type = Class.forName("com.ricemath.beams.Beams$" + name + (single ? "F32" : ""));
        Class<?>[] types = Arrays.stream(type.getRecordComponents()).map(RecordComponent::getType).toArray(Class<?>[]::new);
        Object[] converted = args.clone();
        for (int k = 0; k < args.length; k++) if (types[k] == float.class) converted[k] = ((Number) args[k]).floatValue();
        return type.getConstructor(types).newInstance(converted);
    }
    static Object array(String name, boolean single, List<Object> values) throws Exception {
        Object a = Array.newInstance(Class.forName("com.ricemath.beams.Beams$" + name + (single ? "F32" : "")), values.size());
        for (int k = 0; k < values.size(); k++) Array.set(a, k, values.get(k));
        return a;
    }
    static Object numbers(double[] values, int start, int end, boolean single) {
        if (!single) return Arrays.copyOfRange(values, start, end);
        float[] result = new float[end - start];
        for (int k = start; k < end; k++) result[k - start] = (float) values[k];
        return result;
    }
    static Object call(String name, Object... args) throws Exception {
        for (var m : Beams.class.getMethods()) {
            if (!m.getName().equals(name) || m.getParameterCount() != args.length) continue;
            Class<?>[] types = m.getParameterTypes();
            boolean ok = true;
            for (int k = 0; k < types.length; k++) {
                Class<?> t = types[k];
                if (t == float.class) t = Float.class;
                if (t == double.class) t = Double.class;
                if (t == long.class) t = Long.class;
                if (!t.isInstance(args[k])) ok = false;
            }
            if (!ok) continue;
            try { return m.invoke(null, args); }
            catch (InvocationTargetException ex) {
                if (ex.getCause() instanceof BeamsException error) throw error;
                throw ex;
            }
        }
        throw new AssertionError("No overload: " + name + " " + Arrays.toString(args));
    }
    private static Object replay(String[] row) throws Exception {
        boolean single = row[1].equals("f32");
        String function = row[2], what = row[3];
        double[] a = row[5].equals("-") ? new double[0] : Arrays.stream(row[5].split(","))
            .mapToDouble(v -> Double.longBitsToDouble(Long.parseUnsignedLong(v, 16))).toArray();
        int kind = BEAMS.indexOf(function);
        if (kind >= 0 || function.startsWith("loaded_beam")) {
            Object beam;
            int offset;
            String prefix = "";
            if (kind >= 0) {
                int extra = switch (what) { case "at" -> 3; case "extremes" -> 2; default -> 0; };
                offset = a.length - extra;
                double[] padded = Arrays.copyOf(a, 4);
                for (int k = offset; k < 4; k++) padded[k] = 0;
                beam = record("Beam", single, kind, padded[0], padded[1], padded[2], padded[3]);
            } else {
                int start = function.equals("loaded_beam_supports") ? 1 : 0;
                int n = (int) a[start + 1];
                var loads = new ArrayList<Object>();
                for (int k = 0; k < n; k++) {
                    int p = start + 2 + 5 * k;
                    loads.add(record("Load", single, (int) a[p], a[p+1], a[p+2], a[p+3], a[p+4]));
                }
                beam = record("LoadedBeam", single, a[start], start == 1 ? (int) a[0] : 0, array("Load", single, loads));
                offset = start + 2 + 5 * n;
                prefix = "loaded_";
            }
            var args = new ArrayList<Object>(); args.add(beam);
            for (int k = offset; k < a.length; k++) args.add(scalar(a[k], single));
            Object result = call(camel(prefix + (what.equals("new") ? "reactions" : what)), args.toArray());
            return what.equals("new") ? new double[0] : result;
        }
        if (function.startsWith("influence_")) {
            Object[] args = Arrays.stream(a).mapToObj(v -> scalar(v, single)).toArray();
            return call(camel(function), args);
        }
        if (function.startsWith("moving_")) {
            int lead = function.endsWith("_at") ? 2 : 1;
            int n = (int) a[lead], ns = (int) a[lead + 1];
            var args = new ArrayList<Object>();
            for (int k = 0; k < lead; k++) args.add(scalar(a[k], single));
            args.add(numbers(a, lead + 2, lead + 2 + n, single));
            args.add(numbers(a, lead + 2 + n, lead + 2 + n + ns, single));
            return call(camel(function), args.toArray());
        }
        if (function.startsWith("continuous_")) {
            int n = (int) a[0];
            var spans = new ArrayList<Object>();
            for (int k = 0; k < n; k++) spans.add(record("SpanLoad", single, a[1+4*k], a[2+4*k], a[3+4*k], a[4+4*k]));
            Object values = array("SpanLoad", single, spans);
            if (function.equals("continuous_span_ends")) return call("continuousSpanEnds", values);
            int offset = 1 + n * 4;
            return call("continuousAt", values, (long) a[offset], scalar(a[offset+1], single), scalar(a[offset+2], single), scalar(a[offset+3], single));
        }
        throw new AssertionError("Unmapped replay: " + function);
    }
    static void flatten(Object value, List<Double> result) throws Exception {
        if (value instanceof Number n) result.add(n.doubleValue());
        else if (value.getClass().isArray()) {
            for (int k = 0; k < Array.getLength(value); k++) flatten(Array.get(value, k), result);
        } else for (var component : value.getClass().getRecordComponents()) flatten(component.getAccessor().invoke(value), result);
    }
    /** Runs all native replay rows. @param args the generated result file
     * @throws Exception on a failed call or malformed input
     */
    public static void main(String[] args) throws Exception {
        int count = 0, end = -1;
        for (String line : Files.readAllLines(Path.of(args[0]))) {
            if (line.startsWith("END ")) { end = Integer.parseInt(line.substring(4)); continue; }
            if (line.isBlank()) continue;
            String[] row = line.split("\t");
            if (row.length != 9 || !row[0].equals("R")) throw new AssertionError(line);
            try {
                Object value = replay(row);
                if (!row[6].equals("0")) throw new AssertionError("Expected error: " + line);
                var result = new ArrayList<Double>(); flatten(value, result);
                String bits = result.isEmpty() ? "-" : String.join(",", result.stream().map(v -> String.format("%016x", Double.doubleToRawLongBits(v))).toList());
                if (!bits.equals(row[7])) throw new AssertionError(line + "\ngot " + bits);
            } catch (BeamsException ex) {
                if ((ex.detail().code() & 255) != Integer.parseInt(row[6])) throw new AssertionError(line, ex);
                if (!row[8].equals("-") && !row[8].equals(ex.detail().field())) throw new AssertionError(line, ex);
            }
            count++;
        }
        if (end != count || count < 1000) throw new AssertionError("Incomplete replay: " + count + " / " + end);
        System.out.println("Java replay: " + count + " rows, identical native bits and error kinds");
    }
}
