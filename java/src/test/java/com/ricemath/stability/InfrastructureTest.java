package com.ricemath.stability;

import java.nio.file.Files;
import java.nio.file.Path;
import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.TimeUnit;
import java.util.jar.JarEntry;
import java.util.jar.JarOutputStream;
import java.util.regex.Pattern;

/** Tests loader choices in fresh JVMs and compiles the exact public example. */
public final class InfrastructureTest {
    private InfrastructureTest() {}

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static String run(List<String> command, String environment, boolean success) throws Exception {
        var builder = new ProcessBuilder(command).redirectErrorStream(true);
        builder.environment().remove("RICEMATH_STABILITY_LIB");
        // Prevent launcher JVM options from changing the tested loader paths.
        builder.environment().remove("JAVA_TOOL_OPTIONS");
        builder.environment().remove("JDK_JAVA_OPTIONS");
        builder.environment().remove("_JAVA_OPTIONS");
        if (environment != null) builder.environment().put("RICEMATH_STABILITY_LIB", environment);
        Process process = builder.start();
        var output = new StringBuilder();
        Thread reader = Thread.ofPlatform().start(() -> {
            try (var input = process.inputReader()) {
                input.lines().forEach(line -> output.append(line).append('\n'));
            } catch (java.io.IOException error) { throw new java.io.UncheckedIOException(error); }
        });
        if (!process.waitFor(15, TimeUnit.SECONDS)) {
            process.destroyForcibly();
            throw new AssertionError("subprocess timed out: " + command);
        }
        reader.join();
        check((process.exitValue() == 0) == success, command + "\n" + output);
        return output.toString();
    }

    private static List<String> java(String classpath, String property, String libraryPath, String main) {
        var command = new ArrayList<String>();
        command.add(Path.of(System.getProperty("java.home"), "bin", "java").toString());
        command.add("-XX:-UsePerfData");
        command.add("--enable-native-access=ALL-UNNAMED");
        command.add("-Djava.library.path=" + libraryPath);
        if (property != null) command.add("-Dricemath.stability.lib=" + property);
        command.addAll(List.of("-cp", classpath, main));
        return command;
    }

    private static void example(Path directory, Path nativeFile, String classpath) throws Exception {
        String page = Files.readString(Path.of("java/README.md"));
        var source = Pattern.compile("```java\n(.*?)```", Pattern.DOTALL).matcher(page);
        var expected = Pattern.compile("Output:\\s*```text\n(.*?)```", Pattern.DOTALL).matcher(page);
        check(source.find() && expected.find(), "missing complete page example/output");
        Path file = directory.resolve("Example.java");
        Files.writeString(file, source.group(1));
        run(List.of(Path.of(System.getProperty("java.home"), "bin", "javac").toString(),
            "--release", "22", "-Xlint:all", "-Werror", "-cp", classpath, "-d", directory.toString(), file.toString()), null, true);
        String output = run(java(classpath + java.io.File.pathSeparator + directory,
            nativeFile.toString(), directory.toString(), "Example"), null, true);
        check(output.equals(expected.group(1)), "page output differs: " + output);
        System.out.println("page example: passed");
    }

    private static void loader(Path directory, Path nativeFile, String classpath) throws Exception {
        String missing = directory.resolve("absent").toString();
        String probe = InfrastructureTest.class.getName();
        var property = java(classpath, nativeFile.toString(), missing, probe);
        property.add("probe");
        run(property, missing, true);
        var environment = java(classpath, missing, missing, probe);
        environment.add("probe");
        run(environment, nativeFile.toString(), true);
        // The path-only case has no environment fallback.
        var pathOnly = java(classpath, null, nativeFile.getParent().toString(), probe);
        pathOnly.add("probe");
        run(pathOnly, null, true);
        // An invalid property must fall through to a library packed in the jar.
        Path jar = directory.resolve("native.jar");
        String resource = "native/" + Platform.name(System.getProperty("os.name"), System.getProperty("os.arch"))
            + "/" + nativeFile.getFileName();
        String text = Platform.missing("plan9-riscv64", "x.so");
        check(text.contains("plan9-riscv64") && text.contains("ricemath.stability.lib"), "unsupported platform error");
        try (var output = new JarOutputStream(Files.newOutputStream(jar))) {
            output.putNextEntry(new JarEntry(resource));
            Files.copy(nativeFile, output);
            output.closeEntry();
        }
        var packed = java(classpath + java.io.File.pathSeparator + jar, missing, missing, probe);
        packed.add("probe");
        run(packed, null, true);
        // Fail after every source has been exhausted, with actionable diagnostics.
        var absent = java(classpath, missing, missing, probe);
        absent.add("probe");
        String failure = run(absent, null, false);
        check(failure.contains("ricemath.stability.lib") && failure.contains(nativeFile.getFileName().toString()), "loader diagnosis");
        System.out.println("loader: property, environment, jar, path and missing library passed");
    }

    /** Run the loader and public example checks.
     * @param args optional child-process probe marker
     * @throws Exception if a check fails
     */
    public static void main(String[] args) throws Exception {
        if (args.length != 0) {
            if (!(Stability.eulerLoad(1.0, 1.0, 1.0) > 0)) throw new AssertionError("probe");
            System.out.println("loaded");
            return;
        }
        Path directory = Files.createTempDirectory(Path.of("target/java"), "test-").toAbsolutePath();
        Path nativeFile = Path.of(System.getProperty("ricemath.stability.lib")).toAbsolutePath();
        String classpath = System.getProperty("java.class.path");
        example(directory, nativeFile, classpath);
        loader(directory, nativeFile, classpath);
    }
}
