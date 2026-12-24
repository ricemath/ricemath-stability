package com.ricemath.stability;

/** Lower-level uncertainty propagation: arrays in, one result per output. */
public final class Propagate {
    private Propagate() {}

    /**
     * Propagate uncertainty through a C function that ends in _propagate.
     *
     * @param function the plain function name, for example "euler_load"
     * @param outputs the number of outputs of the function
     * @param values the input values in plain order
     * @param stdDevs the input standard uncertainties, one per value
     * @param correlation a square row-major correlation matrix, or null for the identity matrix
     * @return one result per output
     * @throws StabilityException when the C call rejects the input
     */
    public static UncertainResult[] call(
            String function, int outputs, double[] values, double[] stdDevs, double[][] correlation) {
        int n = values.length;
        if (stdDevs.length != n) throw new IllegalArgumentException("stdDevs must have one entry per value");
        double[] flat = null;
        if (correlation != null) {
            if (correlation.length != n) throw new IllegalArgumentException("correlation must be n by n");
            flat = new double[n * n];
            for (int i = 0; i < n; i++) {
                if (correlation[i].length != n) throw new IllegalArgumentException("correlation must be n by n");
                System.arraycopy(correlation[i], 0, flat, i * n, n);
            }
        }
        return Native.propagate(function, outputs, values, stdDevs, flat);
    }

    /**
     * Propagate uncertainty through a C function, with the inputs as measured numbers.
     *
     * @param function the plain function name
     * @param outputs the number of outputs of the function
     * @param inputs the inputs in plain order
     * @param correlation a square correlation matrix, or null for the identity matrix
     * @return one result per output
     * @throws StabilityException when the C call rejects the input
     */
    public static UncertainResult[] call(
            String function, int outputs, Measured[] inputs, double[][] correlation) {
        double[] values = new double[inputs.length];
        double[] devs = new double[inputs.length];
        for (int i = 0; i < inputs.length; i++) {
            values[i] = inputs[i].value();
            devs[i] = inputs[i].stdDev();
        }
        return call(function, outputs, values, devs, correlation);
    }
}
