package com.ricemath.beams;

import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;

/** Fresh JVMs exercise each native loader route and its failure message. */
public final class LoaderTest {
    private LoaderTest() {}
    private static String run(Path library, String property, String environment, String libraryPath, String extra) throws Exception {
        var command = new ArrayList<String>(List.of(Path.of(System.getProperty("java.home"), "bin", "java").toString(),
            "--enable-native-access=ALL-UNNAMED", "-cp", System.getProperty("java.class.path") + (extra == null || extra.equals("unsupported") ? "" : java.io.File.pathSeparator + extra)));
        if (extra != null && extra.equals("unsupported")) command.add("-Dos.arch=unsupported-cpu");
        if (property != null) command.add("-Dricemath.beams.lib=" + property);
        if (libraryPath != null) command.add("-Djava.library.path=" + libraryPath);
        command.add(LoaderTest.class.getName()); command.add("unsupported".equals(extra) ? "probe-loader" : "probe");
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_BEAMS_LIB");
        if (environment != null) builder.environment().put("RICEMATH_BEAMS_LIB", environment);
        var process = builder.start();
        if (!process.waitFor(10, TimeUnit.SECONDS)) { process.destroyForcibly(); throw new AssertionError("Loader timed out"); }
        String output = new String(process.getInputStream().readAllBytes(), java.nio.charset.StandardCharsets.UTF_8);
        if ("unsupported".equals(extra)) {
            if (process.exitValue() == 0 || !output.contains("unsupported-cpu") || !output.contains("ricemath.beams.lib")) throw new AssertionError(output);
        } else if (property != null && property.endsWith("missing")) {
            if (process.exitValue() == 0 || !output.contains("ricemath.beams.lib") || !output.contains(library.getFileName().toString())) throw new AssertionError(output);
        } else if (process.exitValue() != 0 || output.isBlank()) throw new AssertionError(output);
        return output;
    }
    /** Exercises property, environment and platform resource routes. @param args probe mode or native file
     * @throws Exception on a failed loader route
     */
    public static void main(String[] args) throws Exception {
        if (args[0].equals("platform")) { System.out.println(NativeLibrary.platform()); return; }
        if (args[0].equals("probe-loader")) { NativeLibrary.load(); throw new AssertionError("Missing platform loaded"); }
        if (args[0].equals("probe")) { System.out.println(Beams.version()); return; }
        Path library = Path.of(args[0]).toAbsolutePath();
        String expected = run(library, library.toString(), library + ".missing", null, null);
        if (!expected.equals(run(library, null, library.toString(), null, null))) throw new AssertionError("Environment route");
        String os = System.getProperty("os.name").toLowerCase(java.util.Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : "linux";
        String arch = System.getProperty("os.arch");
        arch = arch.equals("amd64") ? "x86_64" : arch.equals("arm64") ? "aarch64" : arch;
        Path packed = Path.of("target/java-packed/native", os + "-" + arch); Files.createDirectories(packed);
        Files.copy(library, packed.resolve(library.getFileName()), StandardCopyOption.REPLACE_EXISTING);
        if (!expected.equals(run(library, null, null, "target/no-native-library", packed.getParent().getParent().toString()))) throw new AssertionError("Packed resource route");
        run(library, library + ".missing", library.toString(), null, null);
        run(library, null, null, "target/no-native-library", "unsupported");
        System.out.println("Java loader: property, environment, platform resource and missing-platform diagnostic pass");
    }
}
