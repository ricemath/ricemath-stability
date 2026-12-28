<?php

declare(strict_types=1);

namespace RiceMath\Stability;

use FFI\CData;

/** The error of a call. The fields are the fields of the C error detail. */
final class StabilityException extends \RuntimeException
{
    public function __construct(
        public readonly ErrorKind $kind,
        public readonly string $field = '',
        public readonly string $reason = '',
        public readonly int $position = -1,
        public readonly int $set = 0,
        public readonly int $expected = 0,
        public readonly int $found = 0,
        public readonly int $index = 0,
        public readonly float $expectedValue = 0.0,
        public readonly float $foundValue = 0.0,
        public readonly int $status = 0,
    ) {
        parent::__construct($kind->name . ': ' . $field . ': ' . $reason, $status);
    }

    /** Make the exception from a C status code and a filled error detail. */
    public static function fromDetail(int $status, CData $detail): self
    {
        $ffi = Library::ffi();
        $kind = ErrorKind::fromCode($ffi->rm_stability_error_kind($status));
        $position = intdiv($status, 256) - 1;

        return new self(
            kind: $kind,
            field: \FFI::string($detail->field),
            reason: \FFI::string($detail->reason),
            position: $position,
            set: $detail->set,
            expected: $detail->expected,
            found: $detail->found,
            index: $detail->index,
            expectedValue: $detail->expected_value,
            foundValue: $detail->found_value,
            status: $status,
        );
    }
}
