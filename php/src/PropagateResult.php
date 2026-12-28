<?php

declare(strict_types=1);

namespace RiceMath\Stability;

/** The result of a propagate call: one value, standard deviation and note for each output. */
final readonly class PropagateResult
{
    /**
     * @param list<float> $values
     * @param list<float> $stdDevs
     * @param list<int> $notes
     * @param list<float>|null $gradient One row for each output, row-major, or null
     */
    public function __construct(
        public array $values,
        public array $stdDevs,
        public array $notes,
        public ?array $gradient,
    ) {
    }
}
