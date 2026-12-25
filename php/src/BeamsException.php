<?php

declare(strict_types=1);

namespace RiceMath\Beams;

/** The one exception of the package. It holds the kind and the fields of the C error detail. */
final class BeamsException extends \RuntimeException
{
    /**
     * @param int $set bit mask of the numeric fields that are valid: expected 1, found 2, index 4,
     *                 expectedValue 8, foundValue 16. Counts keep the bits of the C uint64 in a PHP int.
     */
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field,
        public readonly string $reason,
        public readonly int $detailCode = 0,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason);
    }

    /** Make the exception from a return code and a filled rm_beams_error_detail. */
    public static function fromDetail(int $code, \FFI\CData $detail): self
    {
        $kind = ErrorKind::tryFrom($code & 255) ?? ErrorKind::UnknownError;
        return new self(
            $kind,
            \FFI::string($detail->field),
            \FFI::string($detail->reason),
            $detail->code,
            $detail->set,
            $detail->expected,
            $detail->found,
            $detail->index,
            $detail->expected_value,
            $detail->found_value,
        );
    }
}
