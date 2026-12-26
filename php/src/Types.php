<?php

declare(strict_types=1);

namespace RiceMath\Beams;

/** A beam: kind 0 to 16 and up to four constructor arguments. Unused arguments are zero. */
final readonly class Beam
{
    public function __construct(
        public int $kind,
        public float $a0 = 0.0,
        public float $a1 = 0.0,
        public float $a2 = 0.0,
        public float $a3 = 0.0,
    ) {
    }

    /** @return list<float> */
    public function args(): array
    {
        return [$this->a0, $this->a1, $this->a2, $this->a3];
    }
}

/** A load: kind 0 point (a, p), 1 couple (a, m), 2 distributed (a1, a2, w1, w2). */
final readonly class Load
{
    public function __construct(
        public int $kind,
        public float $a0 = 0.0,
        public float $a1 = 0.0,
        public float $a2 = 0.0,
        public float $a3 = 0.0,
    ) {
    }

    /** @return list<float> */
    public function args(): array
    {
        return [$this->a0, $this->a1, $this->a2, $this->a3];
    }
}

/** A beam with many loads. supports: 0 simple-simple, 1 fixed-free, 2 fixed-fixed, 3 fixed-simple. */
final readonly class LoadedBeam
{
    /** @param list<Load> $loads */
    public function __construct(public float $length, public int $supports, public array $loads)
    {
    }
}

/** One span of a continuous beam: even load w and one point force p at distance a. */
final readonly class SpanLoad
{
    public function __construct(public float $length, public float $w, public float $p, public float $a)
    {
    }
}

/** One span of the general stiffness method. */
final readonly class StiffnessSpan
{
    /** @param list<Load> $loads */
    public function __construct(public float $length, public float $e, public float $i, public array $loads = [])
    {
    }
}

final readonly class Reactions
{
    public function __construct(
        public float $forceA,
        public float $forceB,
        public float $momentA,
        public float $momentB,
    ) {
    }
}

final readonly class Response
{
    public function __construct(
        public float $shear,
        public float $moment,
        public float $slope,
        public float $deflection,
    ) {
    }
}

final readonly class Extremes
{
    public function __construct(
        public float $momentValue,
        public float $momentX,
        public float $deflectionValue,
        public float $deflectionX,
    ) {
    }
}

final readonly class MovingMoment
{
    public function __construct(public float $value, public float $section, public float $front)
    {
    }
}

final readonly class SpanEnds
{
    public function __construct(
        public float $momentLeft,
        public float $momentRight,
        public float $shearLeft,
        public float $shearRight,
    ) {
    }
}

final readonly class SpanSolution
{
    public function __construct(
        public float $forceA,
        public float $forceB,
        public float $momentA,
        public float $momentB,
        public float $deflectionA,
        public float $slopeA,
        public float $deflectionB,
        public float $slopeB,
    ) {
    }
}

/** A number with its standard deviation. The standard deviation has the unit of the number. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** An exact input: standard deviation zero. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}

/** A beam with measured arguments. Missing arguments are exact zero. */
final readonly class MeasuredBeam
{
    public Measured $a0;
    public Measured $a1;
    public Measured $a2;
    public Measured $a3;

    public function __construct(public int $kind, ?Measured $a0 = null, ?Measured $a1 = null, ?Measured $a2 = null, ?Measured $a3 = null)
    {
        $this->a0 = $a0 ?? Measured::exact(0.0);
        $this->a1 = $a1 ?? Measured::exact(0.0);
        $this->a2 = $a2 ?? Measured::exact(0.0);
        $this->a3 = $a3 ?? Measured::exact(0.0);
    }

    /** @return list<Measured> */
    public function args(): array
    {
        return [$this->a0, $this->a1, $this->a2, $this->a3];
    }
}

/**
 * A result with a standard deviation and a note. note 0: nothing to report; kind 1 near_limit: the result
 * is valid but an input is near a limit; kind 2 unavailable: value and stdDev are NaN.
 * gradient holds the partial derivatives for the propagate calls and is empty otherwise.
 */
final readonly class MeasuredOut
{
    /** @param list<float> $gradient */
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
        public array $gradient = [],
    ) {
    }

    public function isAvailable(): bool
    {
        return ($this->note & 255) !== 2;
    }

    /** The text of the note, or null when the note is 0. */
    public function warning(): ?string
    {
        return $this->note === 0 ? null : Beams::noteText($this->note);
    }
}

final readonly class ReactionsU
{
    public function __construct(
        public MeasuredOut $forceA,
        public MeasuredOut $forceB,
        public MeasuredOut $momentA,
        public MeasuredOut $momentB,
    ) {
    }
}

final readonly class ResponseU
{
    public function __construct(
        public MeasuredOut $shear,
        public MeasuredOut $moment,
        public MeasuredOut $slope,
        public MeasuredOut $deflection,
    ) {
    }
}

final readonly class ExtremesU
{
    public function __construct(
        public MeasuredOut $momentValue,
        public MeasuredOut $momentX,
        public MeasuredOut $deflectionValue,
        public MeasuredOut $deflectionX,
    ) {
    }
}
