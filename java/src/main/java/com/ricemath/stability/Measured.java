package com.ricemath.stability;

/**
 * A number with a standard uncertainty.
 *
 * @param value the value
 * @param stdDev the standard uncertainty: finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Reject a standard uncertainty that is negative, infinite or NaN. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new IllegalArgumentException("stdDev must be finite and not negative: " + stdDev);
        }
    }

    /**
     * A number with no uncertainty.
     *
     * @param x the value
     * @return the number with stdDev 0
     */
    public static Measured exact(double x) {
        return new Measured(x, 0.0);
    }
}
