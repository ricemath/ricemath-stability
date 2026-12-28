package com.ricemath.stability.kotlin

import java.lang.reflect.InvocationTargetException
import java.lang.reflect.Method
import java.nio.file.Files
import java.nio.file.Path
import kotlin.math.abs
import kotlin.math.max
import com.ricemath.stability.StabilityException as JavaError

/** Tests of the Kotlin package. Run with one name: coverage, replay, errors or page. */

private val wrappers: Class<*> = Class.forName("com.ricemath.stability.kotlin.StabilityKt")
private val reflectionDouble: Class<*> = java.lang.Double.TYPE
private val reflectionFloat: Class<*> = java.lang.Float.TYPE
private const val UNCERTAIN_TOLERANCE = 1e-9

private fun check(ok: Boolean, message: String) {
    if (!ok) throw AssertionError(message)
}

private fun camel(snake: String): String {
    val out = StringBuilder()
    var up = false
    for (c in snake) {
        if (c == '_') {
            up = true
        } else {
            out.append(if (up) c.uppercaseChar() else c)
            up = false
        }
    }
    return out.toString()
}

private fun readLines(path: String): List<String> = Files.readAllLines(Path.of(path))

private fun cNames(): Set<String> {
    val pattern = Regex("rm_stability_(\\w+)\\(")
    val headers = listOf("capi/include/ricemath_stability.h", "capi/include/ricemath_stability_uncertain.h")
    return headers.flatMap { h -> pattern.findAll(Files.readString(Path.of(h))).map { it.groupValues[1] }.toList() }
        .toSet()
}

private fun wrapperNames(): Set<String> = wrappers.methods.filter { java.lang.reflect.Modifier.isStatic(it.modifiers) }
    .map { it.name }.toSet()

private fun hasWrapper(function: String, kind: String): Boolean {
    val wanted: Class<*>? = when (kind) {
        "double" -> reflectionDouble
        "float" -> reflectionFloat
        "measured" -> Measured::class.java
        else -> null
    }
    return wrappers.methods.any { m ->
        m.name == function && if (wanted == null) {
            m.parameterCount == 0 || m.parameterTypes[0] == Int::class.javaPrimitiveType
        } else {
            m.parameterCount > 0 && m.parameterTypes[0] == wanted
        }
    }
}

private fun coverage() {
    val names = cNames()
    check(names.isNotEmpty(), "the C headers have no function name")
    val rows = readLines("kotlin/not-in-this-package.tsv").drop(1).filter { it.isNotBlank() }
    val listed = rows.associate { it.substringBefore('\t').removePrefix("rm_stability_") to it.substringAfter('\t') }
    check(listed.values.none { it.isBlank() }, "a line of not-in-this-package.tsv has no reason")
    val missing = names.filter { it !in coveredCalls && it !in listed }.sorted()
    check(missing.isEmpty(), "no Kotlin call and no line in not-in-this-package.tsv for: $missing")
    val stale = listed.keys.filter { it !in names }
    check(stale.isEmpty(), "not-in-this-package.tsv names a function that the headers do not have: $stale")
    for ((cName, value) in coveredCalls) {
        if (cName !in names) continue
        val function = value.substringBefore(':')
        val kind = value.substringAfter(':')
        check(hasWrapper(function, kind), "the wrapper $function ($kind) for $cName does not exist")
    }
    println("coverage: ${names.size} C functions, ${names.count { it in coveredCalls }} with a call, ${listed.size} in not-in-this-package.tsv")
}

private fun number(text: String): Double = when (text) {
    "nan" -> Double.NaN
    "inf" -> Double.POSITIVE_INFINITY
    "-inf" -> Double.NEGATIVE_INFINITY
    else -> text.toDouble()
}

private fun plainMethod(name: String, count: Int, single: Boolean): Method {
    val type = if (single) reflectionFloat else reflectionDouble
    return wrappers.methods.first { m ->
        m.name == camel(name) && m.parameterCount == count && m.parameterTypes.all { it == type }
    }
}

private fun firstValue(result: Any?): Double = when (result) {
    is Number -> result.toDouble()
    else -> {
        val component = result!!.javaClass.recordComponents[0]
        (component.accessor.invoke(result) as Number).toDouble()
    }
}

private fun replayFile(file: String, single: Boolean, seen: MutableSet<String>): Int {
    var count = 0
    for (line in readLines(file)) {
        if (line.startsWith("#") || line.startsWith("function")) continue
        val c = line.split('\t')
        val inputs = c[3].split(',')
        val args = inputs.map { if (single) number(it).toFloat() else number(it) }.toTypedArray<Any>()
        seen.add(camel(c[0]))
        try {
            val result = plainMethod(c[0], args.size, single).invoke(null, *args)
            check(c[5] == "-", "expected error: $line")
            val value = if (result is Number) {
                result.toDouble()
            } else {
                val component = result.javaClass.recordComponents[c[4].toInt()]
                (component.accessor.invoke(result) as Number).toDouble()
            }
            val expected = c[6].toDouble()
            val tolerance = c[8].toDouble() * (if (single) Math.ulp(1.0f).toDouble() else Math.ulp(1.0)) * c[7].toDouble()
            check(abs(value - expected) <= tolerance, "oracle mismatch: $line got $value")
            if (c[9] != "-") {
                val cross = c[9].toDouble()
                check(abs(value - cross) <= tolerance + abs(cross - expected), "cross mismatch: $line")
            }
        } catch (exception: InvocationTargetException) {
            val error = exception.cause as? StabilityException ?: throw exception
            val expected = c[5]
            check(expected != "-", "unexpected error: $line $error")
            if (expected.startsWith("InvalidInput:")) {
                check(error.kind() == JavaError.Kind.INVALID_INPUT, line)
                check(error.field() == expected.substring(13), line)
            } else {
                val kind = if (expected == "NotConverged") JavaError.Kind.NOT_CONVERGED else JavaError.Kind.NOT_FINITE
                check(error.kind() == kind, line)
                if (expected == "NotConverged") check(error.set() == 2, "missing convergence steps: $line")
            }
        }
        count++
    }
    return count
}

private fun replayPlain(single: Boolean, seen: MutableSet<String>) {
    val files = mutableListOf("tests/fixtures/" + (if (single) "cases_f32.tsv" else "cases.tsv"))
    Files.list(Path.of("tests/data")).use { entries ->
        entries.map { it.toString() }
            .filter { it.endsWith(".tsv") && !it.endsWith("uncertain_reference.tsv") && it.endsWith("_f32.tsv") == single }
            .sorted().forEach { files.add(it) }
    }
    val count = files.sumOf { replayFile(it, single, seen) }
    check(count > 600, "the replay has too few rows")
    println((if (single) "float" else "double") + " replay: " + count + " rows")
}

private fun near(got: Double, want: Double, what: String) {
    val scale = max(abs(want), 1e-300)
    check(abs(got - want) <= UNCERTAIN_TOLERANCE * scale + 1e-300, "$what: got $got, want $want")
}

private fun numbers(text: String): List<Double> = text.split(',').map { it.toDouble() }

private fun replayUncertain(seen: MutableSet<String>) {
    var rows = 0
    for (line in readLines("tests/data/uncertain_reference.tsv")) {
        if (line.startsWith("#") || line.startsWith("function\t")) continue
        val f = line.split('\t')
        if (f[3] != "identity") continue
        val values = numbers(f[1])
        val devs = numbers(f[2])
        val name = camel(f[0])
        val inputs = values.indices.map { Measured(values[it], devs[it]) }.toTypedArray<Any>()
        val method = wrappers.methods.first { m ->
            m.name == name && m.parameterCount == inputs.size && m.parameterTypes.all { it == Measured::class.java }
        }
        val output = method.invoke(null, *inputs)
        val r = if (output is Array<*>) output[0] as UncertainResult else output as UncertainResult
        val plain = firstValue(plainMethod(f[0], values.size, false).invoke(null, *values.toTypedArray<Any>()))
        check(r.value.toRawBits() == plain.toRawBits(), "${f[0]} value")
        val gradient = numbers(f[4])
        near(r.stdDev, f[5].toDouble(), "${f[0]} stdDev")
        check(r.gradient.size >= gradient.size, "${f[0]} gradient length")
        for (i in gradient.indices) near(r.gradient[i], gradient[i], "${f[0]} gradient $i")
        seen.add(name)
        rows++
    }
    check(rows > 0, "no uncertain row was replayed")
    println("uncertain replay: $rows rows")
}

private fun replay() {
    val seen = mutableSetOf<String>()
    replayPlain(false, seen)
    replayPlain(true, seen)
    replayUncertain(seen)
    val utilities = setOf("errorKind", "errorKindName", "version")
    for (name in (wrapperNames() - seen - utilities).sorted()) {
        println("no replay data: $name: the replay files have no row for this function")
    }
}

private fun errors() {
    try {
        eulerLoad(e = 200000.0, i = 1e6, lEff = 0.0)
        throw AssertionError("error not raised")
    } catch (error: StabilityException) {
        check(error.kind() == JavaError.Kind.INVALID_INPUT, "kind")
        check(error.position() == 2 && error.field() == "l_eff", "position and field")
        check(error.reason() == "must be finite and greater than 0", "reason")
        check(error.message!!.contains("INVALID_INPUT"), "message")
    }
    check(eulerLoad(1.0, 1.0, 1.0) > 0, "call after an error")
    check(errorKind(769) == JavaError.Kind.INVALID_INPUT, "decode kind")
    check(errorKindName(769) == "invalid_input", "decode name")
    check(version().isNotBlank(), "version")
    check(Measured(3.0).stdDev == 0.0, "default stdDev")
    val rejected = try {
        Measured(1.0, -1.0).toJava()
        false
    } catch (_: IllegalArgumentException) {
        true
    }
    check(rejected, "a negative stdDev is rejected")
    val single = eulerLoad(200000.0f, 8.0f, 4.0f)
    val double = eulerLoad(200000.0, 8.0, 4.0)
    check(abs(single - double) <= 1e-6 * abs(double), "float agrees with double")
    val measured = eulerLoad(Measured(200000.0, 20.0), Measured(8.0, 0.0008), Measured(4.0, 0.0004))
    check(measured.value.toRawBits() == double.toRawBits(), "uncertain value keeps the bits")
    check(measured.stdDev > 0.0 && measured.gradient.size == 3, "uncertain fields")
    println("errors: passed")
}

private fun page() {
    val text = Files.readString(Path.of("kotlin/README.md"))
    check(!text.contains("<!-- package: in preparation -->"), "the page says: in preparation")
    check(text.contains("<!-- functions:begin") && text.contains("<!-- functions:end -->"), "no function table markers")
    check(text.contains("## Release notes"), "no release notes")
    check(text.contains("not-in-this-package.tsv"), "the page does not name not-in-this-package.tsv")
    val functions = coveredCalls.values.map { it.substringBefore(':') }.toSet()
    val missing = functions.filter { !text.contains("`$it(") }.sorted()
    check(missing.isEmpty(), "the table of the page has no line for: $missing")
    val skipped = cNames().filter { it !in coveredCalls && (it.contains("bulk") || it.contains("batch")) }
    val unnamed = skipped.filter { !text.contains(it) }
    check(unnamed.isEmpty(), "the page does not name the bulk or batch calls: $unnamed")
    println("page: ${functions.size} functions in the table")
}

fun main(args: Array<String>) {
    when (args.firstOrNull()) {
        "coverage" -> coverage()
        "replay" -> replay()
        "errors" -> errors()
        "page" -> page()
        else -> throw IllegalArgumentException("give one test name: coverage, replay, errors or page")
    }
}
