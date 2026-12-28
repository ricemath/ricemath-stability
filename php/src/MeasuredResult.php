<?php

declare(strict_types=1);

namespace RiceMath\Stability;

/** A result with a standard deviation and a note code (0 means no note). */
final readonly class MeasuredResult
{
    public function __construct(
        public float $value,
        public float $stdDev,
        public int $note,
    ) {
    }

    /** Return the text of the note, or null when there is no note. */
    public function noteText(): ?string
    {
        return $this->note === 0 ? null : Stability::noteText($this->note);
    }
}
