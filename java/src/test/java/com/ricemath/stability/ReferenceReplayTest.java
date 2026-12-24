package com.ricemath.stability;

import java.io.IOException;
import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.List;

/** Replays tests/data/uncertain_reference.tsv against the Measured overloads (identity rows). */
public final class ReferenceReplayTest {
    private ReferenceReplayTest() {}

    private static final double TOLERANCE = 1e-9;

    private static String camel(String snake) {
        StringBuilder out = new StringBuilder();
        boolean up = false;
        for (char c : snake.toCharArray()) {
            if (c == '_') {
                up = true;
            } else {
                out.append(up ? Character.toUpperCase(c) : c);
                up = false;
            }
        }
        return out.toString();
    }

    private static double[] numbers(String text) {
        return Arrays.stream(text.split(",")).mapToDouble(Double::parseDouble).toArray();
    }

    private static void near(double got, double want, String what) {
        double scale = Math.max(Math.abs(want), 1e-300);
        if (!(Math.abs(got - want) <= TOLERANCE * scale + 1e-300)) {
            throw new AssertionError(what + ": got " + got + ", want " + want);
        }
    }

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static double plain(String name, double[] values) throws ReflectiveOperationException {
        Class<?>[] types = new Class<?>[values.length];
        Arrays.fill(types, double.class);
        Method method = Stability.class.getMethod(camel(name), types);
        Object[] boxed = Arrays.stream(values).boxed().toArray();
        try {
            Object result = method.invoke(null, boxed);
            if (result instanceof double[] list) return list[0];
            if (result instanceof Record record) {
                // A record result: the first component is the reference value.
                return (Double) record.getClass().getRecordComponents()[0].getAccessor().invoke(record);
            }
            return (Double) result;
        } catch (InvocationTargetException error) {
            throw new AssertionError(name + " plain failed: " + error.getCause(), error.getCause());
        }
    }

    private static UncertainResult call(String name, Measured[] inputs) throws ReflectiveOperationException {
        Class<?>[] types = new Class<?>[inputs.length];
        Arrays.fill(types, Measured.class);
        Method method = Stability.class.getMethod(camel(name), types);
        try {
            Object result = method.invoke(null, (Object[]) inputs);
            return result instanceof UncertainResult[] list ? list[0] : (UncertainResult) result;
        } catch (InvocationTargetException error) {
            throw new AssertionError(name + " failed: " + error.getCause(), error.getCause());
        }
    }

    /** Run the replay; any failed assertion exits unsuccessfully.
     * @param args optional path of the table
     * @throws IOException when the table cannot be read
     * @throws ReflectiveOperationException when an overload is missing
     */
    public static void main(String[] args) throws IOException, ReflectiveOperationException {
        List<String> lines = Files.readAllLines(Path.of(args.length > 0 ? args[0] : "tests/data/uncertain_reference.tsv"));
        int rows = 0;
        for (String line : lines) {
            if (line.startsWith("#") || line.startsWith("function\t")) continue;
            String[] f = line.split("\t");
            if (!f[3].equals("identity")) continue;
            double[] values = numbers(f[1]);
            double[] devs = numbers(f[2]);
            Measured[] inputs = new Measured[values.length];
            for (int i = 0; i < inputs.length; i++) inputs[i] = new Measured(values[i], devs[i]);
            UncertainResult r = call(f[0], inputs);
            // The table has no value column: the value must keep the bits of the plain call.
            check(Double.doubleToRawLongBits(r.value()) == Double.doubleToRawLongBits(plain(f[0], values)),
                f[0] + " value");
            double[] gradient = numbers(f[4]);
            near(r.stdDev(), Double.parseDouble(f[5]), f[0] + " stdDev");
            check(r.gradient().length >= gradient.length, f[0] + " gradient length");
            for (int i = 0; i < gradient.length; i++) near(r.gradient()[i], gradient[i], f[0] + " gradient " + i);
            rows++;
        }
        if (rows == 0) throw new AssertionError("no rows replayed");
        System.out.println("reference replay: passed, " + rows + " rows");
    }
}
