package com.ricemath.beams;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.regex.Pattern;

/** Given the C header, every function must have its Java method. */
public final class CoverageTest {
    private CoverageTest() {}

    /** Checks names and the precision of each overload. @param args unused */
    public static void main(String[] args) throws Exception {
        var header = Files.readString(Path.of("capi/include/ricemath_beams.h"));
        var matcher = Pattern.compile("(?:int32_t|const char \\*)\\s*(rm_beams_([a-z0-9_]+))\\s*\\((.*?)\\);", Pattern.DOTALL).matcher(header);
        String page = Files.readString(Path.of("java/README.md"));
        String coverage = Files.readString(Path.of("docs/language-coverage.md"));
        int count = 0;
        while (matcher.find()) {
            if (coverage.contains("| java | " + matcher.group(2) + " |")) {
                count++;
                continue;
            }
            String name = matcher.group(2).replaceFirst("_f32$", "");
            var words = name.split("_");
            var camel = new StringBuilder(words[0]);
            for (int k = 1; k < words.length; k++) {
                camel.append(Character.toUpperCase(words[k].charAt(0))).append(words[k].substring(1));
            }
            boolean single = matcher.group(2).endsWith("_f32");
            boolean found = Arrays.stream(Beams.class.getDeclaredMethods()).anyMatch(m ->
                java.lang.reflect.Modifier.isPublic(m.getModifiers()) && m.getName().equals(camel.toString())
                && (!single || Arrays.stream(m.getParameterTypes()).anyMatch(t ->
                    t == float.class || t == float[].class || t.getSimpleName().contains("F32"))));
            if (!found) throw new AssertionError("Missing binding: " + matcher.group(1));
            if (!page.contains(camel + "(")) throw new AssertionError("Method missing from user page: " + camel);
            count++;
        }
        if (count < 40) throw new AssertionError("Header parser missed functions: " + count);
        System.out.println("Java header coverage: " + count + " functions");
    }
}
