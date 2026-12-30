<?php

declare(strict_types=1);

namespace RiceMath\Beams;

use FFI\CData;

/**
 * Beam calculations over the ricemath-beams C library. All methods are static.
 * A method with the ending F32 uses single precision (the C float) and returns PHP floats.
 * Every computing method throws BeamsException when the library rejects an input.
 */
final class Beams
{
    private const KIND_ARGS = [3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3];

    private function __construct()
    {
    }

    // ---- helpers -------------------------------------------------------------------------

    private static function suffix(bool $s): string
    {
        return $s ? '_f32' : '';
    }

    private static function real(bool $s): string
    {
        return $s ? 'float' : 'double';
    }

    /** Call a C function that writes n items (0 for one item) and throw when its status is not 0. */
    private static function run(string $fn, string $type, int $n, mixed ...$args): CData
    {
        $ffi = Native::ffi();
        $out = $ffi->new($n > 0 ? $type . '[' . $n . ']' : $type);
        $detail = $ffi->new('rm_beams_error_detail');
        $all = [...$args, $n > 0 ? $out : \FFI::addr($out), \FFI::addr($detail)];
        $code = $ffi->$fn(...$all);
        if ($code !== 0) {
            throw BeamsException::fromDetail($code, $detail);
        }
        return $out;
    }

    private static function beamC(Beam $beam, bool $s): CData
    {
        $c = Native::ffi()->new('rm_beams_beam' . self::suffix($s));
        $c->kind = $beam->kind;
        foreach ($beam->args() as $k => $v) {
            $c->args[$k] = $v;
        }
        return $c;
    }

    /** @param list<float> $values */
    private static function numbers(array $values, bool $s): ?CData
    {
        if ($values === []) {
            return null;
        }
        $a = Native::ffi()->new(self::real($s) . '[' . count($values) . ']');
        foreach (array_values($values) as $k => $v) {
            $a[$k] = (float) $v;
        }
        return $a;
    }

    /** @param list<int> $values */
    private static function nodes(array $values): ?CData
    {
        if ($values === []) {
            return null;
        }
        $a = Native::ffi()->new('uint32_t[' . count($values) . ']');
        foreach (array_values($values) as $k => $v) {
            $a[$k] = $v;
        }
        return $a;
    }

    /** @param list<Load> $loads */
    private static function loadsC(array $loads, bool $s): ?CData
    {
        if ($loads === []) {
            return null;
        }
        $a = Native::ffi()->new('rm_beams_load' . self::suffix($s) . '[' . count($loads) . ']');
        foreach (array_values($loads) as $k => $load) {
            $a[$k]->kind = $load->kind;
            foreach ($load->args() as $j => $v) {
                $a[$k]->args[$j] = $v;
            }
        }
        return $a;
    }

    /** @param list<SpanLoad> $spans */
    private static function spanLoadsC(array $spans, bool $s): CData
    {
        $a = Native::ffi()->new('rm_beams_span_load' . self::suffix($s) . '[' . max(1, count($spans)) . ']');
        foreach (array_values($spans) as $k => $sp) {
            $a[$k]->length = $sp->length;
            $a[$k]->w = $sp->w;
            $a[$k]->p = $sp->p;
            $a[$k]->a = $sp->a;
        }
        return $a;
    }

    /**
     * @param list<StiffnessSpan> $spans
     * @param list<CData|null> $keep receives the load arrays, which must outlive the call
     */
    private static function stiffnessC(array $spans, bool $s, array &$keep): CData
    {
        $a = Native::ffi()->new('rm_beams_stiffness_span' . self::suffix($s) . '[' . max(1, count($spans)) . ']');
        foreach (array_values($spans) as $k => $sp) {
            $a[$k]->length = $sp->length;
            $a[$k]->e = $sp->e;
            $a[$k]->i = $sp->i;
            $loads = self::loadsC($sp->loads, $s);
            $keep[] = $loads;
            $a[$k]->loads = $loads === null ? null : \FFI::addr($loads[0]);
            $a[$k]->count = count($sp->loads);
        }
        return $a;
    }

    private static function reactionsOf(CData $o): Reactions
    {
        return new Reactions($o->force_a, $o->force_b, $o->moment_a, $o->moment_b);
    }

    private static function responseOf(CData $o): Response
    {
        return new Response($o->shear, $o->moment, $o->slope, $o->deflection);
    }

    private static function extremesOf(CData $o): Extremes
    {
        return new Extremes($o->moment_value, $o->moment_x, $o->deflection_value, $o->deflection_x);
    }

    // ---- beam types ----------------------------------------------------------------------

    private static function doReactions(Beam $beam, bool $s): Reactions
    {
        $b = self::beamC($beam, $s);
        $t = self::suffix($s);
        return self::reactionsOf(self::run('rm_beams_reactions' . $t, 'rm_beams_reactions' . $t . '_t', 0, \FFI::addr($b)));
    }

    private static function doAt(Beam $beam, float $x, float $e, float $i, bool $s): Response
    {
        $b = self::beamC($beam, $s);
        $t = self::suffix($s);
        return self::responseOf(self::run('rm_beams_at' . $t, 'rm_beams_response' . $t, 0, \FFI::addr($b), $x, $e, $i));
    }

    private static function doExtremes(Beam $beam, float $e, float $i, bool $s): Extremes
    {
        $b = self::beamC($beam, $s);
        $t = self::suffix($s);
        return self::extremesOf(self::run('rm_beams_extremes' . $t, 'rm_beams_extremes' . $t . '_t', 0, \FFI::addr($b), $e, $i));
    }

    /** @param list<float> $couples */
    private static function doSearch(Beam $beam, float $e, float $i, array $couples, bool $s): Extremes
    {
        $b = self::beamC($beam, $s);
        $t = self::suffix($s);
        $c = self::numbers($couples, $s);
        return self::extremesOf(self::run('rm_beams_search_extremes' . $t, 'rm_beams_extremes' . $t . '_t', 0, \FFI::addr($b), $e, $i, $c, count($couples)));
    }

    public static function reactions(Beam $beam): Reactions
    {
        return self::doReactions($beam, false);
    }

    public static function reactionsF32(Beam $beam): Reactions
    {
        return self::doReactions($beam, true);
    }

    public static function at(Beam $beam, float $x, float $e, float $i): Response
    {
        return self::doAt($beam, $x, $e, $i, false);
    }

    public static function atF32(Beam $beam, float $x, float $e, float $i): Response
    {
        return self::doAt($beam, $x, $e, $i, true);
    }

    public static function extremes(Beam $beam, float $e, float $i): Extremes
    {
        return self::doExtremes($beam, $e, $i, false);
    }

    public static function extremesF32(Beam $beam, float $e, float $i): Extremes
    {
        return self::doExtremes($beam, $e, $i, true);
    }

    /** @param list<float> $couples */
    public static function searchExtremes(Beam $beam, float $e, float $i, array $couples = []): Extremes
    {
        return self::doSearch($beam, $e, $i, $couples, false);
    }

    /** @param list<float> $couples */
    public static function searchExtremesF32(Beam $beam, float $e, float $i, array $couples = []): Extremes
    {
        return self::doSearch($beam, $e, $i, $couples, true);
    }

    // ---- superposition engine ------------------------------------------------------------

    /** @param list<CData|null> $keep */
    private static function loadedC(LoadedBeam $beam, bool $s, array &$keep): CData
    {
        $c = Native::ffi()->new('rm_beams_loaded_beam' . self::suffix($s));
        $loads = self::loadsC($beam->loads, $s);
        $keep[] = $loads;
        $c->length = $beam->length;
        $c->supports = $beam->supports;
        $c->loads = $loads === null ? null : \FFI::addr($loads[0]);
        $c->count = count($beam->loads);
        return $c;
    }

    private static function doLoadedReactions(LoadedBeam $beam, bool $s): Reactions
    {
        $keep = [];
        $b = self::loadedC($beam, $s, $keep);
        $t = self::suffix($s);
        return self::reactionsOf(self::run('rm_beams_loaded_reactions' . $t, 'rm_beams_reactions' . $t . '_t', 0, \FFI::addr($b)));
    }

    private static function doLoadedAt(LoadedBeam $beam, float $x, float $e, float $i, bool $s): Response
    {
        $keep = [];
        $b = self::loadedC($beam, $s, $keep);
        $t = self::suffix($s);
        return self::responseOf(self::run('rm_beams_loaded_at' . $t, 'rm_beams_response' . $t, 0, \FFI::addr($b), $x, $e, $i));
    }

    private static function doLoadedExtremes(LoadedBeam $beam, float $e, float $i, bool $s): Extremes
    {
        $keep = [];
        $b = self::loadedC($beam, $s, $keep);
        $t = self::suffix($s);
        return self::extremesOf(self::run('rm_beams_loaded_extremes' . $t, 'rm_beams_extremes' . $t . '_t', 0, \FFI::addr($b), $e, $i));
    }

    public static function loadedReactions(LoadedBeam $beam): Reactions
    {
        return self::doLoadedReactions($beam, false);
    }

    public static function loadedReactionsF32(LoadedBeam $beam): Reactions
    {
        return self::doLoadedReactions($beam, true);
    }

    public static function loadedAt(LoadedBeam $beam, float $x, float $e, float $i): Response
    {
        return self::doLoadedAt($beam, $x, $e, $i, false);
    }

    public static function loadedAtF32(LoadedBeam $beam, float $x, float $e, float $i): Response
    {
        return self::doLoadedAt($beam, $x, $e, $i, true);
    }

    public static function loadedExtremes(LoadedBeam $beam, float $e, float $i): Extremes
    {
        return self::doLoadedExtremes($beam, $e, $i, false);
    }

    public static function loadedExtremesF32(LoadedBeam $beam, float $e, float $i): Extremes
    {
        return self::doLoadedExtremes($beam, $e, $i, true);
    }

    // ---- influence lines -----------------------------------------------------------------

    private static function influence(string $name, bool $s, float ...$args): float
    {
        $t = self::suffix($s);
        return self::run('rm_beams_influence_' . $name . $t, self::real($s), 0, ...$args)->cdata;
    }

    public static function influenceReactionA(float $span, float $loadX): float
    {
        return self::influence('reaction_a', false, $span, $loadX);
    }

    public static function influenceReactionAF32(float $span, float $loadX): float
    {
        return self::influence('reaction_a', true, $span, $loadX);
    }

    public static function influenceReactionB(float $span, float $loadX): float
    {
        return self::influence('reaction_b', false, $span, $loadX);
    }

    public static function influenceReactionBF32(float $span, float $loadX): float
    {
        return self::influence('reaction_b', true, $span, $loadX);
    }

    public static function influenceShear(float $span, float $section, float $loadX): float
    {
        return self::influence('shear', false, $span, $section, $loadX);
    }

    public static function influenceShearF32(float $span, float $section, float $loadX): float
    {
        return self::influence('shear', true, $span, $section, $loadX);
    }

    public static function influenceMoment(float $span, float $section, float $loadX): float
    {
        return self::influence('moment', false, $span, $section, $loadX);
    }

    public static function influenceMomentF32(float $span, float $section, float $loadX): float
    {
        return self::influence('moment', true, $span, $section, $loadX);
    }

    public static function influenceDeflection(float $span, float $section, float $loadX, float $e, float $i): float
    {
        return self::influence('deflection', false, $span, $section, $loadX, $e, $i);
    }

    public static function influenceDeflectionF32(float $span, float $section, float $loadX, float $e, float $i): float
    {
        return self::influence('deflection', true, $span, $section, $loadX, $e, $i);
    }

    public static function influenceSlope(float $span, float $section, float $loadX, float $e, float $i): float
    {
        return self::influence('slope', false, $span, $section, $loadX, $e, $i);
    }

    public static function influenceSlopeF32(float $span, float $section, float $loadX, float $e, float $i): float
    {
        return self::influence('slope', true, $span, $section, $loadX, $e, $i);
    }

    // ---- general stiffness method --------------------------------------------------------

    /**
     * @param list<StiffnessSpan> $spans
     * @param list<int> $supports
     * @return list<SpanSolution>
     */
    private static function doStiffnessSolve(array $spans, array $supports, bool $s): array
    {
        $keep = [];
        $sp = self::stiffnessC($spans, $s, $keep);
        $t = self::suffix($s);
        $n = count($spans);
        $o = self::run('rm_beams_stiffness_solve' . $t, 'rm_beams_span_solution' . $t, max(1, $n), $sp, $n, self::nodes($supports), count($supports));
        $result = [];
        for ($k = 0; $k < $n; $k++) {
            $r = $o[$k];
            $result[] = new SpanSolution($r->force_a, $r->force_b, $r->moment_a, $r->moment_b, $r->deflection_a, $r->slope_a, $r->deflection_b, $r->slope_b);
        }
        return $result;
    }

    /**
     * @param list<StiffnessSpan> $spans
     * @param list<int> $supports
     */
    private static function doStiffnessAt(array $spans, array $supports, int $span, float $x, bool $s): Response
    {
        $keep = [];
        $sp = self::stiffnessC($spans, $s, $keep);
        $t = self::suffix($s);
        return self::responseOf(self::run('rm_beams_stiffness_at' . $t, 'rm_beams_response' . $t, 0, $sp, count($spans), self::nodes($supports), count($supports), $span, $x));
    }

    /**
     * @param list<StiffnessSpan> $spans
     * @param list<int> $supports node codes: 0 free, 1 pinned, 2 fixed; one more than spans
     * @return list<SpanSolution>
     */
    public static function stiffnessSolve(array $spans, array $supports): array
    {
        return self::doStiffnessSolve($spans, $supports, false);
    }

    /**
     * @param list<StiffnessSpan> $spans
     * @param list<int> $supports
     * @return list<SpanSolution>
     */
    public static function stiffnessSolveF32(array $spans, array $supports): array
    {
        return self::doStiffnessSolve($spans, $supports, true);
    }

    /**
     * @param list<StiffnessSpan> $spans
     * @param list<int> $supports
     */
    public static function stiffnessAt(array $spans, array $supports, int $span, float $x): Response
    {
        return self::doStiffnessAt($spans, $supports, $span, $x, false);
    }

    /**
     * @param list<StiffnessSpan> $spans
     * @param list<int> $supports
     */
    public static function stiffnessAtF32(array $spans, array $supports, int $span, float $x): Response
    {
        return self::doStiffnessAt($spans, $supports, $span, $x, true);
    }

    // ---- moving loads --------------------------------------------------------------------

    /**
     * @param list<float> $axles
     * @param list<float> $spacings
     */
    private static function doMoving(bool $at, float $span, float $section, array $axles, array $spacings, bool $s): MovingMoment
    {
        $t = self::suffix($s);
        $lead = $at ? [$span, $section] : [$span];
        $o = self::run(
            'rm_beams_moving_max_moment' . ($at ? '_at' : '') . $t,
            'rm_beams_moving_moment' . $t,
            0,
            ...$lead,
            ...[self::numbers($axles, $s), count($axles), self::numbers($spacings, $s), count($spacings)],
        );
        return new MovingMoment($o->value, $o->section, $o->front);
    }

    /**
     * @param list<float> $axles
     * @param list<float> $spacings
     */
    public static function movingMaxMomentAt(float $span, float $section, array $axles, array $spacings): MovingMoment
    {
        return self::doMoving(true, $span, $section, $axles, $spacings, false);
    }

    /**
     * @param list<float> $axles
     * @param list<float> $spacings
     */
    public static function movingMaxMomentAtF32(float $span, float $section, array $axles, array $spacings): MovingMoment
    {
        return self::doMoving(true, $span, $section, $axles, $spacings, true);
    }

    /**
     * @param list<float> $axles
     * @param list<float> $spacings
     */
    public static function movingMaxMoment(float $span, array $axles, array $spacings): MovingMoment
    {
        return self::doMoving(false, $span, 0.0, $axles, $spacings, false);
    }

    /**
     * @param list<float> $axles
     * @param list<float> $spacings
     */
    public static function movingMaxMomentF32(float $span, array $axles, array $spacings): MovingMoment
    {
        return self::doMoving(false, $span, 0.0, $axles, $spacings, true);
    }

    // ---- continuous beam -----------------------------------------------------------------

    /**
     * @param list<SpanLoad> $spans
     * @return list<SpanEnds>
     */
    private static function doSpanEnds(array $spans, bool $s): array
    {
        $t = self::suffix($s);
        $n = count($spans);
        $o = self::run('rm_beams_continuous_span_ends' . $t, 'rm_beams_span_ends' . $t, max(1, $n), self::spanLoadsC($spans, $s), $n);
        $result = [];
        for ($k = 0; $k < $n; $k++) {
            $result[] = new SpanEnds($o[$k]->moment_left, $o[$k]->moment_right, $o[$k]->shear_left, $o[$k]->shear_right);
        }
        return $result;
    }

    /** @param list<SpanLoad> $spans */
    private static function doContinuousAt(array $spans, int $span, float $x, float $e, float $i, bool $s): Response
    {
        $t = self::suffix($s);
        return self::responseOf(self::run('rm_beams_continuous_at' . $t, 'rm_beams_response' . $t, 0, self::spanLoadsC($spans, $s), count($spans), $span, $x, $e, $i));
    }

    /**
     * @param list<SpanLoad> $spans
     * @return list<Extremes>
     */
    private static function doContinuousExtremes(array $spans, float $e, float $i, bool $s): array
    {
        $t = self::suffix($s);
        $n = count($spans);
        $o = self::run('rm_beams_continuous_extremes' . $t, 'rm_beams_extremes' . $t . '_t', max(1, $n), self::spanLoadsC($spans, $s), $n, $e, $i);
        $result = [];
        for ($k = 0; $k < $n; $k++) {
            $result[] = self::extremesOf($o[$k]);
        }
        return $result;
    }

    /**
     * @param list<SpanLoad> $spans
     * @return list<SpanEnds>
     */
    public static function continuousSpanEnds(array $spans): array
    {
        return self::doSpanEnds($spans, false);
    }

    /**
     * @param list<SpanLoad> $spans
     * @return list<SpanEnds>
     */
    public static function continuousSpanEndsF32(array $spans): array
    {
        return self::doSpanEnds($spans, true);
    }

    /** @param list<SpanLoad> $spans */
    public static function continuousAt(array $spans, int $span, float $x, float $e, float $i): Response
    {
        return self::doContinuousAt($spans, $span, $x, $e, $i, false);
    }

    /** @param list<SpanLoad> $spans */
    public static function continuousAtF32(array $spans, int $span, float $x, float $e, float $i): Response
    {
        return self::doContinuousAt($spans, $span, $x, $e, $i, true);
    }

    /**
     * @param list<SpanLoad> $spans
     * @return list<Extremes>
     */
    public static function continuousExtremes(array $spans, float $e, float $i): array
    {
        return self::doContinuousExtremes($spans, $e, $i, false);
    }

    /**
     * @param list<SpanLoad> $spans
     * @return list<Extremes>
     */
    public static function continuousExtremesF32(array $spans, float $e, float $i): array
    {
        return self::doContinuousExtremes($spans, $e, $i, true);
    }

    // ---- names ---------------------------------------------------------------------------

    public static function errorKind(int $code): int
    {
        return Native::ffi()->rm_beams_error_kind($code);
    }

    public static function errorKindName(int $code): string
    {
        return (string) Native::ffi()->rm_beams_error_kind_name($code);
    }

    public static function statusName(int $status): string
    {
        return (string) Native::ffi()->rm_beams_status_name($status);
    }

    public static function kindName(int $kind): string
    {
        return (string) Native::ffi()->rm_beams_kind_name($kind);
    }

    public static function version(): string
    {
        return (string) Native::ffi()->rm_beams_version();
    }

    // ---- numbers with an uncertainty (double precision) ----------------------------------

    public static function noteText(int $note): string
    {
        return (string) Native::ffi()->rm_beams_note_text($note);
    }

    private static function measuredC(Measured $m): CData
    {
        $c = Native::ffi()->new('rm_measured');
        $c->value = $m->value;
        $c->std_dev = $m->stdDev;
        return $c;
    }

    private static function outOf(CData $o): MeasuredOut
    {
        return new MeasuredOut($o->value, $o->std_dev, $o->note);
    }

    private static function beamUC(MeasuredBeam $beam): CData
    {
        $c = Native::ffi()->new('rm_beams_beam_u');
        $c->kind = $beam->kind;
        foreach ($beam->args() as $k => $m) {
            $c->args[$k]->value = $m->value;
            $c->args[$k]->std_dev = $m->stdDev;
        }
        return $c;
    }

    public static function reactionsU(MeasuredBeam $beam): ReactionsU
    {
        $b = self::beamUC($beam);
        $o = self::run('rm_beams_reactions_u', 'rm_beams_reactions_u_t', 0, \FFI::addr($b));
        return new ReactionsU(self::outOf($o->force_a), self::outOf($o->force_b), self::outOf($o->moment_a), self::outOf($o->moment_b));
    }

    public static function atU(MeasuredBeam $beam, Measured $x, Measured $e, Measured $i): ResponseU
    {
        $b = self::beamUC($beam);
        $o = self::run('rm_beams_at_u', 'rm_beams_response_u_t', 0, \FFI::addr($b), self::measuredC($x), self::measuredC($e), self::measuredC($i));
        return new ResponseU(self::outOf($o->shear), self::outOf($o->moment), self::outOf($o->slope), self::outOf($o->deflection));
    }

    public static function extremesU(MeasuredBeam $beam, Measured $e, Measured $i): ExtremesU
    {
        $b = self::beamUC($beam);
        $o = self::run('rm_beams_extremes_u', 'rm_beams_extremes_u_t', 0, \FFI::addr($b), self::measuredC($e), self::measuredC($i));
        return new ExtremesU(self::outOf($o->moment_value), self::outOf($o->moment_x), self::outOf($o->deflection_value), self::outOf($o->deflection_x));
    }

    private static function influenceU(string $name, Measured ...$args): MeasuredOut
    {
        $c = array_map(self::measuredC(...), $args);
        return self::outOf(self::run('rm_beams_influence_' . $name . '_u', 'rm_measured_out', 0, ...$c));
    }

    public static function influenceReactionAU(Measured $span, Measured $loadX): MeasuredOut
    {
        return self::influenceU('reaction_a', $span, $loadX);
    }

    public static function influenceReactionBU(Measured $span, Measured $loadX): MeasuredOut
    {
        return self::influenceU('reaction_b', $span, $loadX);
    }

    public static function influenceShearU(Measured $span, Measured $section, Measured $loadX): MeasuredOut
    {
        return self::influenceU('shear', $span, $section, $loadX);
    }

    public static function influenceMomentU(Measured $span, Measured $section, Measured $loadX): MeasuredOut
    {
        return self::influenceU('moment', $span, $section, $loadX);
    }

    public static function influenceDeflectionU(Measured $span, Measured $section, Measured $loadX, Measured $e, Measured $i): MeasuredOut
    {
        return self::influenceU('deflection', $span, $section, $loadX, $e, $i);
    }

    public static function influenceSlopeU(Measured $span, Measured $section, Measured $loadX, Measured $e, Measured $i): MeasuredOut
    {
        return self::influenceU('slope', $span, $section, $loadX, $e, $i);
    }

    /**
     * Run a propagate call. $kind is null for an influence line.
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr row-major n by n correlation matrix, or null for none
     * @return list<MeasuredOut>
     */
    private static function propagate(string $fn, ?int $kind, int $n, int $outs, array $values, array $stdDevs, ?array $corr): array
    {
        if (count($values) !== $n || count($stdDevs) !== $n || ($corr !== null && count($corr) !== $n * $n)) {
            throw new BeamsException(ErrorKind::LengthMismatch, 'values', 'expected ' . $n . ' values, ' . $n . ' std_devs and n*n corr');
        }
        $ffi = Native::ffi();
        $ov = $ffi->new('double[' . $outs . ']');
        $os = $ffi->new('double[' . $outs . ']');
        $on = $ffi->new('int32_t[' . $outs . ']');
        $og = $ffi->new('double[' . ($outs * $n) . ']');
        $detail = $ffi->new('rm_beams_error_detail');
        $in = [self::numbers($values, false), self::numbers($stdDevs, false), $corr === null ? null : self::numbers($corr, false)];
        $lead = $kind === null ? [] : [$kind];
        $code = $ffi->$fn(...$lead, ...$in, ...[$ov, $os, $on, $og, \FFI::addr($detail)]);
        if ($code !== 0) {
            throw BeamsException::fromDetail($code, $detail);
        }
        $result = [];
        for ($k = 0; $k < $outs; $k++) {
            $g = [];
            for ($j = 0; $j < $n; $j++) {
                $g[] = $og[$k * $n + $j];
            }
            $result[] = new MeasuredOut($ov[$k], $os[$k], $on[$k], $g);
        }
        return $result;
    }

    private static function beamInputs(int $kind, int $extra): int
    {
        if ($kind < 0 || $kind >= count(self::KIND_ARGS)) {
            throw new BeamsException(ErrorKind::InvalidInput, 'kind', 'unknown beam kind');
        }
        return self::KIND_ARGS[$kind] + $extra;
    }

    /**
     * Inputs are the arguments of the beam kind (3, 2, 4 and so on, see the page) in order.
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     * @return list<MeasuredOut>
     */
    public static function reactionsPropagate(int $kind, array $values, array $stdDevs, ?array $corr = null): array
    {
        return self::propagate('rm_beams_reactions_propagate', $kind, self::beamInputs($kind, 0), 4, $values, $stdDevs, $corr);
    }

    /**
     * Inputs are the beam arguments, then x, e and i.
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     * @return list<MeasuredOut>
     */
    public static function atPropagate(int $kind, array $values, array $stdDevs, ?array $corr = null): array
    {
        return self::propagate('rm_beams_at_propagate', $kind, self::beamInputs($kind, 3), 4, $values, $stdDevs, $corr);
    }

    /**
     * Inputs are the beam arguments, then e and i.
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     * @return list<MeasuredOut>
     */
    public static function extremesPropagate(int $kind, array $values, array $stdDevs, ?array $corr = null): array
    {
        return self::propagate('rm_beams_extremes_propagate', $kind, self::beamInputs($kind, 2), 4, $values, $stdDevs, $corr);
    }

    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     */
    public static function influenceReactionAPropagate(array $values, array $stdDevs, ?array $corr = null): MeasuredOut
    {
        return self::propagate('rm_beams_influence_reaction_a_propagate', null, 2, 1, $values, $stdDevs, $corr)[0];
    }

    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     */
    public static function influenceReactionBPropagate(array $values, array $stdDevs, ?array $corr = null): MeasuredOut
    {
        return self::propagate('rm_beams_influence_reaction_b_propagate', null, 2, 1, $values, $stdDevs, $corr)[0];
    }

    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     */
    public static function influenceShearPropagate(array $values, array $stdDevs, ?array $corr = null): MeasuredOut
    {
        return self::propagate('rm_beams_influence_shear_propagate', null, 3, 1, $values, $stdDevs, $corr)[0];
    }

    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     */
    public static function influenceMomentPropagate(array $values, array $stdDevs, ?array $corr = null): MeasuredOut
    {
        return self::propagate('rm_beams_influence_moment_propagate', null, 3, 1, $values, $stdDevs, $corr)[0];
    }

    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     */
    public static function influenceDeflectionPropagate(array $values, array $stdDevs, ?array $corr = null): MeasuredOut
    {
        return self::propagate('rm_beams_influence_deflection_propagate', null, 5, 1, $values, $stdDevs, $corr)[0];
    }

    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<float>|null $corr
     */
    public static function influenceSlopePropagate(array $values, array $stdDevs, ?array $corr = null): MeasuredOut
    {
        return self::propagate('rm_beams_influence_slope_propagate', null, 5, 1, $values, $stdDevs, $corr)[0];
    }
}
