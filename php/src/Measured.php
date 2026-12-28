<?php

declare(strict_types=1);

namespace RiceMath\Stability;

/** An input with a standard deviation; a standard deviation of 0 means an exact input. */
final readonly class Measured
{
    public function __construct(public float $value, public float $stdDev = 0.0)
    {
    }

    /** Return an exact input. */
    public static function exact(float $value): self
    {
        return new self($value, 0.0);
    }
}
