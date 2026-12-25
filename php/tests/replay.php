<?php

declare(strict_types=1);

// Given the native fixture results (target/java/fixture_results.tsv), the PHP calls give the same bits and error kinds.
require __DIR__ . '/support.php';

use RiceMath\Beams\{Beams, BeamsException, Load, LoadedBeam, SpanLoad, Beam};

use function RiceMath\Beams\Tests\{bootstrap, camel, check, fail, root};

bootstrap();
const BEAMS = ['simple_point', 'simple_uniform', 'simple_partial_uniform', 'simple_triangular', 'simple_couple',
    'simple_end_moments', 'cantilever_point', 'cantilever_uniform', 'cantilever_end_couple',
    'cantilever_partial_uniform', 'cantilever_triangular', 'fixed_point', 'fixed_uniform', 'propped_point',
    'propped_uniform', 'overhang_point', 'overhang_uniform'];

function flatten(mixed $value, array &$out): void
{
    if (is_float($value) || is_int($value)) {
        $out[] = (float) $value;
    } elseif (is_array($value)) {
        foreach ($value as $item) {
            flatten($item, $out);
        }
    } else {
        foreach (get_object_vars($value) as $item) {
            flatten($item, $out);
        }
    }
}

/** @param list<float> $a */
function replay(array $row): mixed
{
    $single = $row[1] === 'f32';
    $function = $row[2];
    $what = $row[3];
    $a = $row[5] === '-' ? [] : array_map(
        static fn(string $h): float => unpack('E', hex2bin($h))[1],
        explode(',', $row[5]),
    );
    $f32 = $single ? 'F32' : '';
    $kind = array_search($function, BEAMS, true);
    if ($kind !== false || str_starts_with($function, 'loaded_beam')) {
        $prefix = '';
        if ($kind !== false) {
            $extra = match ($what) { 'at' => 3, 'extremes' => 2, default => 0 };
            $offset = count($a) - $extra;
            $p = array_slice(array_pad(array_slice($a, 0, $offset), 4, 0.0), 0, 4);
            $beam = new Beam($kind, $p[0], $p[1], $p[2], $p[3]);
        } else {
            $start = $function === 'loaded_beam_supports' ? 1 : 0;
            $n = (int) $a[$start + 1];
            $loads = [];
            for ($k = 0; $k < $n; $k++) {
                $p = $start + 2 + 5 * $k;
                $loads[] = new Load((int) $a[$p], $a[$p + 1], $a[$p + 2], $a[$p + 3], $a[$p + 4]);
            }
            $beam = new LoadedBeam($a[$start], $start === 1 ? (int) $a[0] : 0, $loads);
            $offset = $start + 2 + 5 * $n;
            $prefix = 'loaded_';
        }
        $method = camel($prefix . ($what === 'new' ? 'reactions' : $what)) . $f32;
        $result = Beams::$method($beam, ...array_slice($a, $offset));
        return $what === 'new' ? [] : $result;
    }
    if (str_starts_with($function, 'influence_')) {
        $method = camel($function) . $f32;
        return Beams::$method(...$a);
    }
    if (str_starts_with($function, 'moving_')) {
        $lead = str_ends_with($function, '_at') ? 2 : 1;
        $n = (int) $a[$lead];
        $ns = (int) $a[$lead + 1];
        $method = camel($function) . $f32;
        return Beams::$method(
            ...array_slice($a, 0, $lead),
            ...[array_slice($a, $lead + 2, $n), array_slice($a, $lead + 2 + $n, $ns)],
        );
    }
    if (str_starts_with($function, 'continuous_')) {
        $n = (int) $a[0];
        $spans = [];
        for ($k = 0; $k < $n; $k++) {
            $spans[] = new SpanLoad($a[1 + 4 * $k], $a[2 + 4 * $k], $a[3 + 4 * $k], $a[4 + 4 * $k]);
        }
        if ($function === 'continuous_span_ends') {
            return $f32 ? Beams::continuousSpanEndsF32($spans) : Beams::continuousSpanEnds($spans);
        }
        $o = 1 + $n * 4;
        $args = [$spans, (int) $a[$o], $a[$o + 1], $a[$o + 2], $a[$o + 3]];
        return $f32 ? Beams::continuousAtF32(...$args) : Beams::continuousAt(...$args);
    }
    fail('Unmapped replay: ' . $function);
}

$path = $argv[1] ?? root() . '/target/java/fixture_results.tsv';
check(is_file($path), "replay data $path is missing");
$count = 0;
$end = -1;
foreach (explode("\n", (string) file_get_contents($path)) as $line) {
    if (str_starts_with($line, 'END ')) {
        $end = (int) substr($line, 4);
        continue;
    }
    if (trim($line) === '') {
        continue;
    }
    $row = explode("\t", $line);
    check(count($row) === 9 && $row[0] === 'R', "bad row: $line");
    try {
        $value = replay($row);
        check($row[6] === '0', "Expected error: $line");
        $flat = [];
        flatten($value, $flat);
        $bits = $flat === [] ? '-' : implode(',', array_map(static fn(float $v): string => bin2hex(pack('E', $v)), $flat));
        check($bits === $row[7], "$line\ngot $bits");
    } catch (BeamsException $ex) {
        check(($ex->detailCode & 255) === (int) $row[6], "$line\n" . $ex->getMessage());
        check($row[8] === '-' || $row[8] === $ex->field, "$line\nfield " . $ex->field);
    }
    $count++;
}
check($end === $count && $count >= 1000, "Incomplete replay: $count / $end");
echo "PHP replay: $count rows compared, identical native bits and error kinds\n";
