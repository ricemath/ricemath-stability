package com.ricemath.stability;

import java.util.ArrayList;
import java.util.List;

/**
 * One output of a propagate call. An unavailable output has NaN numbers and a reason; reading
 * its value, stdDev or gradient throws {@link StabilityException}.
 *
 * @param value the output value
 * @param stdDev the standard uncertainty of the output
 * @param gradient the partial derivatives of this output, one per input, or an empty array
 * @param note the C note: 0, or kind + 256 * (input position + 1)
 * @param reason the reason the output is unavailable, or an empty string
 */
public record UncertainResult(double value, double stdDev, double[] gradient, int note, String reason) {
    private static final System.Logger LOG = System.getLogger(UncertainResult.class.getName());

    static final int NEAR_LIMIT = 1;
    static final int UNAVAILABLE = 2;

    /** Copy the gradient so the record cannot change. */
    public UncertainResult {
        gradient = gradient.clone();
    }

    /**
     * Build a result and write one System.Logger WARNING when it has a near_limit note.
     *
     * @param value the value
     * @param stdDev the standard uncertainty
     * @param gradient the gradient row
     * @param note the C note
     * @param reason the reason text for an unavailable output
     * @return the result
     */
    static UncertainResult of(double value, double stdDev, double[] gradient, int note, String reason) {
        var result = new UncertainResult(value, stdDev, gradient, note, reason);
        if ((note & 255) == NEAR_LIMIT) {
            LOG.log(System.Logger.Level.WARNING, "stability result " + result.warningsText());
        }
        return result;
    }

    /**
     * Tell whether the output has a value.
     *
     * @return false when the output is unavailable
     */
    public boolean isAvailable() {
        return (note & 255) != UNAVAILABLE;
    }

    private void require() {
        if (!isAvailable()) throw new StabilityException(StabilityException.Kind.UNAVAILABLE, "", reason);
    }

    /**
     * The output value.
     *
     * @return the value
     * @throws StabilityException when the output is unavailable
     */
    @Override
    public double value() {
        require();
        return value;
    }

    /**
     * The standard uncertainty.
     *
     * @return the standard uncertainty
     * @throws StabilityException when the output is unavailable
     */
    @Override
    public double stdDev() {
        require();
        return stdDev;
    }

    /**
     * The gradient of this output with respect to the inputs.
     *
     * @return a copy of the gradient
     * @throws StabilityException when the output is unavailable
     */
    @Override
    public double[] gradient() {
        require();
        return gradient.clone();
    }

    /**
     * The warnings of this result.
     *
     * @return a list that holds "near_limit" text when the C call gave that note, else it is empty
     */
    public List<String> warnings() {
        var list = new ArrayList<String>();
        if ((note & 255) == NEAR_LIMIT) {
            int position = (note >>> 8) - 1;
            list.add(position >= 0 ? "near_limit: input " + position : "near_limit");
        }
        return List.copyOf(list);
    }

    private String warningsText() {
        return "warnings=" + warnings();
    }

    @Override
    public String toString() {
        if (!isAvailable()) return "UncertainResult[unavailable: " + reason + "]";
        return "UncertainResult[value=" + value + ", stdDev=" + stdDev + ", " + warningsText() + "]";
    }
}
