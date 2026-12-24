package com.ricemath.stability;

import java.lang.reflect.Method;
import java.lang.reflect.Modifier;
import java.util.Arrays;

/** Checks of the Measured overloads of the in-scope plain methods. */
public final class MeasuredOverloadTest {
    private MeasuredOverloadTest() {}

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static void overloads() {
        int found = 0;
        for (Method plain : Stability.class.getDeclaredMethods()) {
            if (!Modifier.isPublic(plain.getModifiers()) || plain.getParameterCount() == 0) continue;
            if (plain.getParameterTypes()[0] != double.class) continue;
            Class<?>[] types = new Class<?>[plain.getParameterCount()];
            Arrays.fill(types, Measured.class);
            try {
                Method overload = Stability.class.getMethod(plain.getName(), types);
                Class<?> want = plain.getReturnType() == double.class ? UncertainResult.class : UncertainResult[].class;
                check(overload.getReturnType() == want, "return type of " + plain.getName());
                found++;
            } catch (NoSuchMethodException error) {
                throw new AssertionError("no Measured overload for " + plain.getName());
            }
        }
        check(found == 40, "40 in-scope methods, found " + found);
        System.out.println("overloads: passed");
    }

    private static void exactBits() {
        var r = Stability.eulerLoad(Measured.exact(200000.0), Measured.exact(1e6), Measured.exact(5000.0));
        check(Double.doubleToRawLongBits(r.value())
            == Double.doubleToRawLongBits(Stability.eulerLoad(200000.0, 1e6, 5000.0)), "bits");
        check(r.stdDev() == 0.0, "std_dev 0");
        System.out.println("exact bits: passed");
    }

    private static void limits() {
        var near = Stability.amplificationUniformLoad(new Measured(0.99, 0.01));
        check(near.warnings().stream().anyMatch(w -> w.startsWith("near_limit")), "near_limit warning");
        check(near.warnings().get(0).contains("input 0"), "warning names input");
        try {
            Stability.amplificationUniformLoad(Measured.exact(1.5));
            throw new AssertionError("no error");
        } catch (StabilityException error) {
            check(error.kind() == StabilityException.Kind.INVALID_INPUT, "same kind as plain");
        }
        try {
            Stability.amplificationUniformLoad(2.0);
            throw new AssertionError("no plain error");
        } catch (StabilityException error) {
            check(error.kind() == StabilityException.Kind.INVALID_INPUT, "plain kind");
        }
        System.out.println("limits: passed");
    }

    private static void seams() {
        // Corner: Johnson parabola joins Euler at the transition slenderness.
        double lambda = Math.PI * Math.sqrt(2.0 * 200000.0 / 250.0);
        var corner = Stability.johnsonStress(new Measured(250.0, 0.0), new Measured(200000.0, 0.0),
            new Measured(lambda, 0.1));
        check(corner.isAvailable() && corner.stdDev() >= 0.0, "corner gives a result");
        check(corner.warnings().stream().anyMatch(w -> w.startsWith("near_limit")), "corner near_limit");
        // Jump: the mode output of the plate coefficient steps at a seam.
        UncertainResult[] pair = Stability.plateKCompression(new Measured(Math.sqrt(2.0), 0.01));
        check(pair.length == 2, "two outputs");
        check(pair[0].isAvailable() && !pair[1].isAvailable(), "mode unavailable, k normal");
        check(!pair[1].reason().isEmpty(), "reason given");
        System.out.println("seams: passed");
    }

    private static void errors() {
        try {
            Stability.eulerLoad(new Measured(-1.0, 0.0), Measured.exact(1.0), Measured.exact(1.0));
            throw new AssertionError("no error");
        } catch (StabilityException error) {
            check(!error.field().isEmpty() && !error.reason().isEmpty(), "names input and reason");
        }
        System.out.println("errors: passed");
    }

    /** Run all checks; any failed assertion exits unsuccessfully.
     * @param args unused
     */
    public static void main(String[] args) {
        overloads(); exactBits(); limits(); seams(); errors();
    }
}
