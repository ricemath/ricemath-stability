package com.ricemath.stability;

import java.util.ArrayList;
import java.util.logging.Handler;
import java.util.logging.Level;
import java.util.logging.LogRecord;

/** Checks of Measured, the result record, the Propagate bridge and the new exception kinds. */
public final class UncertainTest {
    private UncertainTest() {}

    private static final double[] VALUES = {200000.0, 1e6, 5000.0};
    private static final double[] DEVS = {2000.0, 1e4, 25.0};

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static void near(double a, double b, String message) {
        check(Math.abs(a - b) <= 1e-9 * Math.max(1.0, Math.abs(b)), message + ": " + a + " vs " + b);
    }

    private static void measured() {
        for (double bad : new double[] {-1.0, Double.POSITIVE_INFINITY, Double.NaN}) {
            try {
                new Measured(1.0, bad);
                throw new AssertionError("no error for " + bad);
            } catch (IllegalArgumentException error) {
                check(error.getMessage().contains("stdDev"), "message names stdDev");
            }
        }
        var exact = Measured.exact(3.5);
        check(exact.value() == 3.5 && exact.stdDev() == 0.0, "exact");
        System.out.println("measured: passed");
    }

    private static void unavailable() {
        var result = UncertainResult.of(Double.NaN, Double.NaN, new double[] {Double.NaN}, 2, "jump across a seam");
        check(!result.isAvailable(), "isAvailable");
        try {
            result.value();
            throw new AssertionError("no exception");
        } catch (StabilityException error) {
            check(error.kind() == StabilityException.Kind.UNAVAILABLE, "kind");
            check(error.reason().equals("jump across a seam"), "reason");
        }
        check(StabilityException.decode(7) == StabilityException.Kind.JUMP, "jump kind");
        check(StabilityException.decode(6) == StabilityException.Kind.UNKNOWN_ERROR, "unknown kind");
        check(StabilityException.decode(1) == StabilityException.Kind.INVALID_INPUT, "plain kind");
        System.out.println("unavailable: passed");
    }

    private static void propagation() {
        int n = 3;
        var plain = Propagate.call("euler_load", 1, VALUES, DEVS, null);
        var identity = new double[][] {{1, 0, 0}, {0, 1, 0}, {0, 0, 1}};
        var withIdentity = Propagate.call("euler_load", 1, VALUES, DEVS, identity);
        double[] g = plain[0].gradient();
        double variance = 0.0;
        for (int i = 0; i < n; i++) variance += g[i] * g[i] * DEVS[i] * DEVS[i];
        near(plain[0].stdDev() * plain[0].stdDev(), variance, "identity variance");
        near(withIdentity[0].stdDev(), plain[0].stdDev(), "explicit identity");
        near(plain[0].value(), Stability.eulerLoad(VALUES[0], VALUES[1], VALUES[2]), "value");
        near(g[0], plain[0].value() / VALUES[0], "analytic gradient e");
        near(g[2], -2.0 * plain[0].value() / VALUES[2], "analytic gradient l");

        double[][] r = {{1.0, 0.3, -0.2}, {0.3, 1.0, 0.1}, {-0.2, 0.1, 1.0}};
        var correlated = Propagate.call("euler_load", 1,
            new Measured[] {new Measured(VALUES[0], DEVS[0]), new Measured(VALUES[1], DEVS[1]),
                new Measured(VALUES[2], DEVS[2])}, r);
        double sum = 0.0;
        for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) sum += g[i] * g[j] * DEVS[i] * DEVS[j] * r[i][j];
        near(correlated[0].stdDev() * correlated[0].stdDev(), sum, "correlated variance");

        var exact = Propagate.call("euler_load", 1, VALUES, new double[n], null);
        check(exact[0].stdDev() == 0.0, "exact inputs give std_dev 0");

        try {
            Propagate.call("euler_load", 1, VALUES, new double[] {-1.0, 0.0, 0.0}, null);
            throw new AssertionError("bad std_dev accepted");
        } catch (StabilityException error) {
            check(error.field().equals("std_dev"), "error names std_dev");
        }
        System.out.println("propagation: passed");
    }

    private static void warnings() {
        var records = new ArrayList<LogRecord>();
        var logger = java.util.logging.Logger.getLogger(UncertainResult.class.getName());
        var handler = new Handler() {
            @Override public void publish(LogRecord record) { records.add(record); }
            @Override public void flush() { }
            @Override public void close() { }
        };
        logger.addHandler(handler);
        try {
            var result = UncertainResult.of(1.0, 0.1, new double[] {1.0}, 1 + 256 * 2, "");
            check(result.warnings().size() == 1, "one warning");
            check(result.toString().contains("near_limit"), "toString shows warning");
            long warned = records.stream().filter(x -> x.getLevel() == Level.WARNING).count();
            check(warned == 1, "one WARNING, got " + warned);
            var quiet = UncertainResult.of(1.0, 0.1, new double[] {1.0}, 0, "");
            check(quiet.warnings().isEmpty() && records.size() == 1, "no warning without a note");
        } finally {
            logger.removeHandler(handler);
        }
        System.out.println("warnings: passed");
    }

    /** Run all checks; any failed assertion exits unsuccessfully.
     * @param args unused
     */
    public static void main(String[] args) {
        measured(); unavailable(); propagation(); warnings();
    }
}
