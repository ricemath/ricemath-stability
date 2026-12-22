package com.ricemath.stability;

import java.io.IOException;
import java.lang.foreign.Arena;
import java.lang.foreign.FunctionDescriptor;
import java.lang.foreign.Linker;
import java.lang.foreign.MemoryLayout;
import java.lang.foreign.MemorySegment;
import java.lang.foreign.SymbolLookup;
import java.lang.foreign.ValueLayout;
import java.lang.invoke.MethodHandle;
import java.nio.file.Files;
import java.nio.file.Path;
import java.nio.file.StandardCopyOption;
import java.util.ArrayList;
import java.util.concurrent.ConcurrentHashMap;

/** Internal ABI and process-lifetime symbol lookup; call memory is always confined. */
final class Native {
    private static final Linker LINKER = Linker.nativeLinker();
    private static final SymbolLookup LIBRARY = load();
    private static final ConcurrentHashMap<String, MethodHandle> HANDLES = new ConcurrentHashMap<>();

    private Native() {}

    // FFM requires native access; the header defines the ABI used at this boundary.
    @SuppressWarnings("restricted")
    private static SymbolLookup load() {
        String filename = System.mapLibraryName("ricemath_stability_capi");
        var failures = new ArrayList<Throwable>();
        String property = System.getProperty("ricemath.stability.lib");
        String environment = System.getenv("RICEMATH_STABILITY_LIB");
        for (String candidate : new String[] {property, environment}) {
            if (candidate == null || candidate.isBlank()) continue;
            try { return SymbolLookup.libraryLookup(Path.of(candidate).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        }
        // Packaging may supply this resource for the current operating system and architecture.
        String resource = "/com/ricemath/stability/native/" + System.getProperty("os.name")
            .toLowerCase(java.util.Locale.ROOT).replace(' ', '-') + "-" + System.getProperty("os.arch") + "/" + filename;
        try (var input = Native.class.getResourceAsStream(resource)) {
            if (input != null) {
                Path directory = Files.createTempDirectory("ricemath-stability-");
                directory.toFile().deleteOnExit();
                Path extracted = directory.resolve(filename);
                Files.copy(input, extracted, StandardCopyOption.REPLACE_EXISTING);
                extracted.toFile().deleteOnExit();
                return SymbolLookup.libraryLookup(extracted, Arena.global());
            }
        } catch (IOException | IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        for (String directory : System.getProperty("java.library.path", "").split(java.io.File.pathSeparator)) {
            try { return SymbolLookup.libraryLookup(Path.of(directory, filename).toAbsolutePath(), Arena.global()); }
            catch (IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        }
        try { return SymbolLookup.libraryLookup(filename, Arena.global()); }
        catch (IllegalArgumentException | UnsatisfiedLinkError error) { failures.add(error); }
        var error = new UnsatisfiedLinkError("Cannot load " + filename
            + "; set -Dricemath.stability.lib=/path/" + filename
            + " or RICEMATH_STABILITY_LIB, or install it on java.library.path");
        failures.forEach(error::addSuppressed);
        throw error;
    }

    // FFM requires native access; the header defines the ABI used at this boundary.
    @SuppressWarnings("restricted")
    static MethodHandle handle(String name, FunctionDescriptor descriptor) {
        return HANDLES.computeIfAbsent(name, key -> LINKER.downcallHandle(
            LIBRARY.find("rm_stability_" + key).orElseThrow(
                () -> new UnsatisfiedLinkError("Missing C symbol rm_stability_" + key)), descriptor));
    }

    static double[] call(String name, boolean single, int outputs, double... inputs) {
        var number = single ? ValueLayout.JAVA_FLOAT : ValueLayout.JAVA_DOUBLE;
        var layouts = new MemoryLayout[inputs.length + outputs + 1];
        java.util.Arrays.fill(layouts, 0, inputs.length, number);
        java.util.Arrays.fill(layouts, inputs.length, layouts.length, ValueLayout.ADDRESS);
        var method = handle(name + (single ? "_f32" : ""), FunctionDescriptor.of(ValueLayout.JAVA_INT, layouts));
        try (Arena arena = Arena.ofConfined()) {
            var arguments = new ArrayList<Object>();
            for (double input : inputs) {
                if (single) arguments.add((float) input);
                else arguments.add(input);
            }
            var results = new ArrayList<MemorySegment>();
            for (int i = 0; i < outputs; i++) {
                var result = arena.allocate(number);
                results.add(result);
                arguments.add(result);
            }
            MemorySegment detail = arena.allocate(208, 8);
            arguments.add(detail);
            int status;
            try { status = (int) method.invokeWithArguments(arguments); }
            catch (RuntimeException | Error error) { throw error; }
            catch (Throwable error) { throw new IllegalStateException("C invocation failed", error); }
            if (status != 0) throw new StabilityException(status, detail);
            double[] values = new double[outputs];
            for (int i = 0; i < outputs; i++) values[i] = single
                ? results.get(i).get(ValueLayout.JAVA_FLOAT, 0) : results.get(i).get(ValueLayout.JAVA_DOUBLE, 0);
            return values;
        }
    }

    // FFM requires native access; the header defines the ABI used at this boundary.
    @SuppressWarnings("restricted")
    static Object utility(String name, boolean argument, int code, boolean string) {
        var result = string ? ValueLayout.ADDRESS : ValueLayout.JAVA_INT;
        var descriptor = argument ? FunctionDescriptor.of(result, ValueLayout.JAVA_INT) : FunctionDescriptor.of(result);
        try {
            var method = handle(name, descriptor);
            Object value = argument ? method.invokeWithArguments(code) : method.invokeWithArguments();
            return string ? ((MemorySegment) value).reinterpret(256).getString(0) : value;
        } catch (RuntimeException | Error error) { throw error; }
        catch (Throwable error) { throw new IllegalStateException("C invocation failed", error); }
    }
}
