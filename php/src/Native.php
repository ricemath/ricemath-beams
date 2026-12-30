<?php

declare(strict_types=1);

namespace RiceMath\Beams;

/** Loads the C library. Order: RICEMATH_BEAMS_LIB, then php/lib/, then the system search. */
final class Native
{
    private static ?\FFI $ffi = null;

    /** The file name of the C library on this system. */
    public static function fileName(): string
    {
        return match (PHP_OS_FAMILY) {
            'Darwin' => 'libricemath_beams_capi.dylib',
            'Windows' => 'ricemath_beams_capi.dll',
            default => 'libricemath_beams_capi.so',
        };
    }

    /** The C declarations that FFI::cdef reads. */
    public static function declarations(): string
    {
        $text = file_get_contents(__DIR__ . '/declarations.h');
        if ($text === false) {
            throw new BeamsException(ErrorKind::LibraryNotFound, 'declarations', 'cannot read declarations.h');
        }
        return $text;
    }

    public static function ffi(): \FFI
    {
        return self::$ffi ??= self::load(getenv('RICEMATH_BEAMS_LIB') ?: null, dirname(__DIR__) . '/lib');
    }

    /** Try each place in order and name every place that failed. */
    public static function load(?string $envPath, string $libDir): \FFI
    {
        $places = [];
        if ($envPath !== null) {
            $places['RICEMATH_BEAMS_LIB=' . $envPath] = $envPath;
        }
        $places['folder ' . $libDir] = $libDir . DIRECTORY_SEPARATOR . self::fileName();
        $places['system search for ' . self::fileName()] = self::fileName();
        $tried = [];
        foreach ($places as $label => $path) {
            try {
                if (str_contains($path, DIRECTORY_SEPARATOR) && !is_file($path)) {
                    $tried[] = $label . ' (no such file)';
                    continue;
                }
                return \FFI::cdef(self::declarations(), $path);
            } catch (\FFI\Exception $e) {
                $tried[] = $label . ' (' . $e->getMessage() . ')';
            }
        }
        throw new BeamsException(ErrorKind::LibraryNotFound, 'library', 'tried: ' . implode('; ', $tried));
    }
}
