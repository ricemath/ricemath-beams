<?php

declare(strict_types=1);

// Shared helpers of the PHP test programs. A failure prints a line and ends the program with exit code 1.
// Run each test from the root of the repository: php -d ffi.enable=1 php/tests/<name>.php

namespace RiceMath\Beams\Tests;

function fail(string $message): never
{
    fwrite(STDERR, 'FAIL: ' . $message . "\n");
    exit(1);
}

function check(bool $condition, string $message): void
{
    if (!$condition) {
        fail($message);
    }
}

function root(): string
{
    return dirname(__DIR__, 2);
}

function bootstrap(): void
{
    set_exception_handler(static function (\Throwable $e): never {
        fail(get_class($e) . ': ' . $e->getMessage());
    });
    set_error_handler(static function (int $no, string $text, string $file, int $line): never {
        fail("PHP error $text at $file:$line");
    });
    chdir(root());
    if (getenv('RICEMATH_BEAMS_LIB') === false) {
        putenv('RICEMATH_BEAMS_LIB=' . root() . '/target/release/' . \RiceMath\Beams\Native::fileName());
    }
}

require_once dirname(__DIR__) . '/src/autoload.php';

/** @return list<string> the C function names (with rm_beams_) of both headers, in order */
function headerFunctions(): array
{
    $names = [];
    foreach (['ricemath_beams.h', 'ricemath_beams_uncertain.h'] as $file) {
        $text = file_get_contents(root() . '/capi/include/' . $file);
        $text = preg_replace('#/\*.*?\*/#s', '', (string) $text);
        preg_match_all('/(?:int32_t|const char \*)\s*(rm_beams_[a-z0-9_]+)\s*\(/', (string) $text, $m);
        array_push($names, ...$m[1]);
    }
    return $names;
}

function camel(string $name): string
{
    $words = explode('_', $name);
    return $words[0] . implode('', array_map('ucfirst', array_slice($words, 1)));
}
