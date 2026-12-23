package com.ricemath.beams;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Locale;

final class NativeLibrary {
    private NativeLibrary() {}

    static String platform() {
        String os = System.getProperty("os.name").toLowerCase(Locale.ROOT);
        os = os.startsWith("windows") ? "windows" : os.startsWith("mac") ? "macos" : os;
        String arch = System.getProperty("os.arch").toLowerCase(Locale.ROOT);
        arch = switch (arch) {
            case "amd64", "x86_64" -> "x86_64";
            case "arm64", "aarch64" -> "aarch64";
            default -> arch;
        };
        return os + "-" + arch;
    }

    static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_beams_capi");
        String platform = platform();
        String property = System.getProperty("ricemath.beams.lib");
        String environment = System.getenv("RICEMATH_BEAMS_LIB");
        try {
            if (property != null && !property.isBlank()) return open(Path.of(property));
            if (environment != null && !environment.isBlank()) return open(Path.of(environment));
            String resource = "/native/" + platform + "/" + filename;
            try (var stream = NativeLibrary.class.getResourceAsStream(resource)) {
                if (stream == null) throw new IOException("Jar has no " + resource);
                Path directory = Files.createTempDirectory("ricemath-beams-");
                Path extracted = directory.resolve(filename);
                // Delete-on-exit is a fallback if loading fails before the shutdown hook exists.
                directory.toFile().deleteOnExit();
                extracted.toFile().deleteOnExit();
                Files.copy(stream, extracted);
                return openExtracted(directory, extracted);
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError ex) {
            var error = new UnsatisfiedLinkError("Cannot load " + filename + " for " + platform
                + "; set -Dricemath.beams.lib=/path/to/" + filename
                + " or RICEMATH_BEAMS_LIB. " + ex.getMessage());
            error.initCause(ex);
            throw error;
        }
    }

    @SuppressWarnings("restricted") // Native access is explicitly enabled by the caller.
    private static SymbolLookup openExtracted(Path directory, Path extracted) {
        Arena arena = Arena.ofShared();
        try {
            SymbolLookup lookup = SymbolLookup.libraryLookup(extracted, arena);
            Runtime.getRuntime().addShutdownHook(new Thread(() -> {
                arena.close(); // Unload first so Windows can remove the DLL.
                try {
                    Files.deleteIfExists(extracted);
                    Files.deleteIfExists(directory);
                } catch (IOException ex) {
                    // The delete-on-exit fallback will retry after shutdown hooks finish.
                }
            }, "ricemath-beams-cleanup"));
            return lookup;
        } catch (RuntimeException | Error ex) {
            arena.close();
            throw ex;
        }
    }

    @SuppressWarnings("restricted") // Native access is explicitly enabled by the caller.
    private static SymbolLookup open(Path path) { return SymbolLookup.libraryLookup(path, Arena.global()); }
}
