package com.ricemath.beams;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.SymbolLookup;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;

final class NativeLibrary {
    private NativeLibrary() {}

    static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_beams_capi");
        String property = System.getProperty("ricemath.beams.lib");
        String environment = System.getenv("RICEMATH_BEAMS_LIB");
        try {
            if (property != null && !property.isBlank()) return open(Path.of(property));
            if (environment != null && !environment.isBlank()) return open(Path.of(environment));
            try (var stream = NativeLibrary.class.getResourceAsStream("/native/" + filename)) {
                if (stream != null) {
                    Path extracted = Files.createTempDirectory("ricemath-beams-").resolve(filename);
                    extracted.getParent().toFile().deleteOnExit();
                    extracted.toFile().deleteOnExit();
                    Files.copy(stream, extracted, StandardCopyOption.REPLACE_EXISTING);
                    return open(extracted);
                }
            }
            System.loadLibrary("ricemath_beams_capi");
            return SymbolLookup.loaderLookup();
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError ex) {
            var error = new UnsatisfiedLinkError("Cannot load " + filename
                + "; set -Dricemath.beams.lib=/path/to/" + filename
                + " or RICEMATH_BEAMS_LIB. " + ex.getMessage());
            error.initCause(ex);
            throw error;
        }
    }
    @SuppressWarnings("restricted") // Native access is explicitly enabled by the caller.
    private static SymbolLookup open(Path path) { return SymbolLookup.libraryLookup(path, Arena.global()); }
}
