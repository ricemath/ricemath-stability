package com.ricemath.stability;

import java.lang.reflect.InvocationTargetException;
import java.lang.reflect.Method;
import java.nio.file.Files;
import java.nio.file.Path;
import java.util.Arrays;
import java.util.concurrent.Callable;
import java.util.concurrent.Executors;
import java.util.regex.Pattern;

/** Plain Java coverage, fixture, error, page and concurrency checks. */
public final class BindingTest {
    private BindingTest() {}

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static String camel(String name) {
        var result = new StringBuilder();
        boolean upper = false;
        for (char c : name.toCharArray()) {
            if (c == '_') upper = true;
            else { result.append(upper ? Character.toUpperCase(c) : c); upper = false; }
        }
        return result.toString();
    }

    private static Method method(String name, int count, boolean single) throws Exception {
        var types = new Class<?>[count];
        Arrays.fill(types, single ? float.class : double.class);
        return Stability.class.getMethod(camel(name), types);
    }

    private static void coverage() throws Exception {
        String header = Files.readString(Path.of("capi/include/ricemath_stability.h"));
        String page = Files.readString(Path.of("java/README.md"));
        var matches = Pattern.compile("rm_stability_(\\w+)\\(([^;]*)\\);").matcher(header);
        int count = 0;
        while (matches.find()) {
            String name = matches.group(1);
            boolean single = name.endsWith("_f32");
            String base = single ? name.substring(0, name.length() - 4) : name;
            if (base.equals("version")) Stability.class.getMethod("version");
            else if (base.startsWith("error_kind")) Stability.class.getMethod(camel(base), int.class);
            else {
                int inputs = (int) Arrays.stream(matches.group(2).split(","))
                    .filter(s -> !s.contains("*")).count();
                method(base, inputs, single);
            }
            check(page.contains("`" + camel(base) + "`"), "page missing " + name);
            count++;
        }
        check(count > 70, "header coverage is empty");
        System.out.println("coverage: " + count + " C declarations");
    }

    private static double number(String value) {
        return switch (value) {
            case "nan" -> Double.NaN;
            case "inf" -> Double.POSITIVE_INFINITY;
            case "-inf" -> Double.NEGATIVE_INFINITY;
            default -> Double.parseDouble(value);
        };
    }

    private static void replay(boolean single) throws Exception {
        int count = 0;
        var files = new java.util.ArrayList<Path>();
        files.add(Path.of("tests/fixtures/" + (single ? "cases_f32.tsv" : "cases.tsv")));
        try (var entries = Files.list(Path.of("tests/data"))) {
            // tests/uncertain.rs replays uncertain_reference.tsv; it is not a plain table.
            entries.filter(p -> p.toString().endsWith(".tsv"))
                .filter(p -> !p.getFileName().toString().equals("uncertain_reference.tsv"))
                .filter(p -> p.toString().endsWith("_f32.tsv") == single).sorted().forEach(files::add);
        }
        for (Path file : files) {
            for (String line : Files.readAllLines(file)) {
                if (line.startsWith("#") || line.startsWith("function")) continue;
                String[] c = line.split("\\t");
                String[] inputs = c[3].split(",");
                Object[] args = new Object[inputs.length];
                for (int i = 0; i < args.length; i++) {
                    if (single) args[i] = (float) number(inputs[i]);
                    else args[i] = number(inputs[i]);
                }
                try {
                    Object result = method(c[0], args.length, single).invoke(null, args);
                    check(c[5].equals("-"), "expected error: " + line);
                    double value;
                    if (result instanceof Number n) value = n.doubleValue();
                    else {
                        var component = result.getClass().getRecordComponents()[Integer.parseInt(c[4])];
                        value = ((Number) component.getAccessor().invoke(result)).doubleValue();
                    }
                    double expected = Double.parseDouble(c[6]);
                    double tolerance = Double.parseDouble(c[8]) * (single ? Math.ulp(1.0f) : Math.ulp(1.0)) * Double.parseDouble(c[7]);
                    check(Math.abs(value - expected) <= tolerance, "oracle mismatch: " + line + " got " + value);
                    if (!c[9].equals("-")) {
                        double cross = Double.parseDouble(c[9]);
                        check(Math.abs(value - cross) <= tolerance + Math.abs(cross - expected), "cross mismatch: " + line);
                    }
                } catch (InvocationTargetException exception) {
                    if (!(exception.getCause() instanceof StabilityException error)) throw exception;
                    String expected = c[5];
                    check(!expected.equals("-"), "unexpected error: " + line + " " + error);
                    if (expected.startsWith("InvalidInput:")) {
                        check(error.kind() == StabilityException.Kind.INVALID_INPUT, line);
                        check(error.field().equals(expected.substring(13)), line);
                    } else {
                        check(error.kind() == (expected.equals("NotConverged")
                            ? StabilityException.Kind.NOT_CONVERGED : StabilityException.Kind.NOT_FINITE), line);
                        if (expected.equals("NotConverged")) {
                            check(error.set() == 2, "missing convergence steps: " + line);
                        }
                    }
                }
                count++;
            }
        }
        check(count > 600, "empty replay");
        System.out.println((single ? "f32" : "f64") + " replay: " + count);
    }

    private static void errors() {
        try {
            Stability.eulerLoad(200000.0, 1e6, 0.0);
            throw new AssertionError("error not raised");
        } catch (StabilityException error) {
            check(error.kind() == StabilityException.Kind.INVALID_INPUT, "kind");
            check(error.position() == 2 && error.field().equals("l_eff"), "position/field");
            check(error.reason().equals("must be finite and greater than 0"), "reason");
            check(error.getMessage().contains("INVALID_INPUT"), "message");
            check(error.set() == 0 && error.expected() == 0 && error.found() == 0
                && error.index() == 0 && error.expectedValue() == 0 && error.foundValue() == 0, "detail fields");
        }
        check(Stability.eulerLoad(1.0, 1.0, 1.0) > 0, "call after error");
        check(Stability.errorKind(769) == StabilityException.Kind.INVALID_INPUT, "decode kind");
        check(Stability.errorKindName(769).equals("invalid_input"), "decode name");
        check(!Stability.version().isBlank(), "version");
        System.out.println("errors: passed");
    }

    private static void threads() throws Exception {
        double expected = Stability.eulerStress(200000.0, 100.0);
        var barrier = new java.util.concurrent.CyclicBarrier(4);
        try (var pool = Executors.newFixedThreadPool(4)) {
            var tasks = new java.util.ArrayList<Callable<Boolean>>();
            for (int lane = 0; lane < 4; lane++) {
                final int input = lane % 3;
                tasks.add(() -> {
                    barrier.await();
                    for (int i = 0; i < 100; i++) {
                        check(Stability.eulerStress(200000.0, 100.0) == expected, "thread result");
                        double[] values = {1.0, 1.0, 1.0};
                        values[input] = -1.0;
                        try {
                            Stability.eulerLoad(values[0], values[1], values[2]);
                            throw new AssertionError("missing error");
                        } catch (StabilityException error) {
                            check(error.position() == input, "thread detail position");
                            check(error.field().equals(new String[] {"e", "i", "l_eff"}[input]), "thread field");
                        }
                    }
                    return true;
                });
            }
            for (var future : pool.invokeAll(tasks)) check(future.get(), "thread failed");
        }
        System.out.println("threads: 4 passed");
    }

    /** Run all checks; any failed assertion exits unsuccessfully.
     * @param args unused
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        coverage(); replay(false); replay(true); errors(); threads();
    }
}
