using System;
using System.Collections.Generic;
using System.Globalization;
using System.IO;
using System.Linq;
using System.Reflection;
using System.Text.RegularExpressions;
using System.Threading.Tasks;
using RiceMath.Stability;

namespace RiceMath.Stability.Tests;

internal static class Program
{
    // Header functions without a method of their own; the reason is in csharp/README.md.
    private static readonly string[] Excluded = ["rm_stability_error_kind"];

    private static int failures;

    private static int Main()
    {
        string root = FindRoot();
#if !PACKAGE_REPLAY
        if (string.IsNullOrEmpty(Environment.GetEnvironmentVariable("RICEMATH_STABILITY_LIB")))
        {
            string file = OperatingSystem.IsWindows() ? "ricemath_stability_capi.dll"
                : OperatingSystem.IsMacOS() ? "libricemath_stability_capi.dylib" : "libricemath_stability_capi.so";
            Environment.SetEnvironmentVariable("RICEMATH_STABILITY_LIB", Path.Combine(root, "target", "release", file));
        }
#endif

        Run("header coverage", () => Coverage(root));
        Run("f64 replay", () => Replay(root, false));
        Run("f32 replay", () => Replay(root, true));
        Run("errors", Errors);
        Run("threads", () => Threads(root));
        Run("plain overloads", PlainCalls);
        Run("uncertain reference replay", () => UncertainReplay(root));
        Run("uncertain behavior", UncertainBehavior);
        Run("README uncertain example", () => ReadmeExample(root));
        Console.WriteLine(failures == 0 ? "csharp tests: ok" : "csharp tests: " + failures + " failed");
        return failures == 0 ? 0 : 1;
    }

    private static void Run(string name, Action test)
    {
        try
        {
            test();
            Console.WriteLine("ok: " + name);
        }
        catch (Exception exception)
        {
            failures++;
            Console.WriteLine("FAIL: " + name + ": " + exception.Message);
        }
    }

    private static void Check(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string FindRoot()
    {
        foreach (string start in new[] { Directory.GetCurrentDirectory(), AppContext.BaseDirectory })
        {
            for (DirectoryInfo? d = new(start); d != null; d = d.Parent)
            {
                if (File.Exists(Path.Combine(d.FullName, "capi", "include", "ricemath_stability.h")))
                {
                    return d.FullName;
                }
            }
        }

        throw new InvalidOperationException("repository root not found");
    }

    private static string Pascal(string snake)
    {
        return string.Concat(snake.Split('_').Select(p => char.ToUpperInvariant(p[0]) + p[1..]));
    }

    private static MethodInfo? Find(string function, int arity, bool single)
    {
        Type kind = single ? typeof(float) : typeof(double);
        return typeof(Stability).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(m => m.Name == Pascal(function) && m.GetParameters().Length == arity
                && m.GetParameters().All(p => p.ParameterType == kind));
    }

    private static void Coverage(string root)
    {
        string header = File.ReadAllText(Path.Combine(root, "capi", "include", "ricemath_stability.h"));
        string readme = File.ReadAllText(Path.Combine(root, "csharp", "README.md"));
        var names = Regex.Matches(header, @"^(?:int32_t|const char \*)\s*(rm_stability_\w+)\(", RegexOptions.Multiline)
            .Select(m => m.Groups[1].Value).ToList();
        Check(names.Count > 70, "header list is empty");
        foreach (string name in names)
        {
            string bare = name["rm_stability_".Length..];
            if (bare.EndsWith("_f32", StringComparison.Ordinal))
            {
                bare = bare[..^4];
            }

            bool has = typeof(Stability).GetMethods(BindingFlags.Public | BindingFlags.Static).Any(m => m.Name == Pascal(bare));
            if (!has)
            {
                Check(Array.IndexOf(Excluded, name) >= 0, "no method and no exception entry: " + name);
                Check(readme.Contains(name, StringComparison.Ordinal), "README names no reason for " + name);
            }
        }

        Console.WriteLine("coverage: " + names.Count + " C declarations");
    }

    private static double Number(string text)
    {
        return text switch
        {
            "nan" => double.NaN,
            "inf" => double.PositiveInfinity,
            "-inf" => double.NegativeInfinity,
            _ => double.Parse(text, CultureInfo.InvariantCulture),
        };
    }

    private static List<string[]> Rows(string root, bool single)
    {
        var files = new List<string> { Path.Combine(root, "tests", "fixtures", single ? "cases_f32.tsv" : "cases.tsv") };
        files.AddRange(Directory.GetFiles(Path.Combine(root, "tests", "data"), "*.tsv")
            // uncertain_reference.tsv is not a plain table; tests/uncertain.rs replays it.
            .Where(p => Path.GetFileName(p) != "uncertain_reference.tsv")
            .Where(p => p.EndsWith("_f32.tsv", StringComparison.Ordinal) == single).OrderBy(p => p, StringComparer.Ordinal));
        return files.SelectMany(File.ReadAllLines)
            .Where(l => !l.StartsWith('#') && !l.StartsWith("function", StringComparison.Ordinal))
            .Select(l => l.Split('\t')).ToList();
    }

    private static object Invoke(string[] c, bool single)
    {
        string[] inputs = c[3].Split(',');
        object[] args = inputs.Select(i => single ? (object)(float)Number(i) : Number(i)).ToArray();
        MethodInfo method = Find(c[0], args.Length, single) ?? throw new InvalidOperationException("no method " + c[0]);
        try
        {
            return method.Invoke(null, args)!;
        }
        catch (TargetInvocationException e) when (e.InnerException != null)
        {
            throw e.InnerException;
        }
    }

    private static double Value(object result, int index)
    {
        if (result is double or float)
        {
            return Convert.ToDouble(result, CultureInfo.InvariantCulture);
        }

        object part = result.GetType().GetProperties().Where(p => p.GetIndexParameters().Length == 0 && p.Name != "EqualityContract")
            .ElementAt(index).GetValue(result)!;
        return Convert.ToDouble(part, CultureInfo.InvariantCulture);
    }

    private static void Replay(string root, bool single)
    {
        int count = 0;
        foreach (string[] c in Rows(root, single))
        {
            string line = string.Join('\t', c);
            try
            {
                object result = Invoke(c, single);
                Check(c[5] == "-", "expected an error: " + line);
                double value = Value(result, int.Parse(c[4], CultureInfo.InvariantCulture));
                double expected = Number(c[6]);
                double eps = single ? Math.Pow(2, -23) : Math.Pow(2, -52);
                double tolerance = Number(c[8]) * eps * Number(c[7]);
                Check(Math.Abs(value - expected) <= tolerance, "mismatch: " + line + " got " + value);
                if (c[9] != "-")
                {
                    double cross = Number(c[9]);
                    Check(Math.Abs(value - cross) <= tolerance + Math.Abs(cross - expected), "cross mismatch: " + line);
                }
            }
            catch (StabilityException error)
            {
                Check(c[5] != "-", "unexpected error: " + line + " " + error.Message);
                if (c[5].StartsWith("InvalidInput:", StringComparison.Ordinal))
                {
                    Check(error.Kind == StabilityErrorKind.InvalidInput, "kind: " + line);
                    Check(error.Field == c[5]["InvalidInput:".Length..], "field: " + line);
                }
                else
                {
                    StabilityErrorKind want = c[5] == "NotConverged" ? StabilityErrorKind.NotConverged : StabilityErrorKind.NotFinite;
                    Check(error.Kind == want, "kind: " + line);
                }
            }

            count++;
        }

        Check(count > 600, "empty replay");
        Console.WriteLine((single ? "f32" : "f64") + " replay: " + count);
    }

    private static void Errors()
    {
        StabilityException e = Assert<StabilityException>(() => Stability.EulerLoad(1.0, 1.0, 0.0));
        Check(e.Kind == StabilityErrorKind.InvalidInput, "kind");
        Check(e.Field == "l_eff", "field " + e.Field);
        Check(e.Position == 2, "position " + e.Position);
        Check(e.Reason == "must be finite and greater than 0", "reason text " + e.Reason);
        Check(e.Kind + ": " + e.Field + ": " + e.Reason == "InvalidInput: l_eff: must be finite and greater than 0", "example line");
        Check(Stability.EulerLoad(200000.0, 1e6, 3000.0).ToString("F6", CultureInfo.InvariantCulture) == "219324.542246", "example value");
        Check(e.Reason.Length > 0 && e.Message.Contains("l_eff", StringComparison.Ordinal), "reason");
        StabilityException f = Assert<StabilityException>(() => Stability.EulerLoad(double.NaN, 1.0, 1.0));
        Check(f.Kind is StabilityErrorKind.InvalidInput or StabilityErrorKind.NotFinite, "NaN kind");
        Check(Stability.Version().Length > 0, "version");
        Check(Stability.ErrorKindName(1) == "invalid_input", "kind name");
        Check(Math.Abs(Stability.EulerLoad(1.0, 1.0, 1.0) - Math.PI * Math.PI) < 1e-12, "euler value");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T e)
        {
            return e;
        }

        throw new InvalidOperationException("no exception");
    }

    private static void Threads(string root)
    {
        List<string[]> rows = Rows(root, false).Where(c => c[0] == "euler_load" && c[5] == "-").ToList();
        Check(rows.Count > 0, "no euler_load rows");
        Task[] tasks = Enumerable.Range(0, 4).Select(_ => Task.Run(() =>
        {
            for (int round = 0; round < 200; round++)
            {
                foreach (string[] c in rows)
                {
                    double value = Value(Invoke(c, false), 0);
                    double tolerance = Number(c[8]) * Math.Pow(2, -52) * Number(c[7]);
                    Check(Math.Abs(value - Number(c[6])) <= tolerance, "thread mismatch " + c[2]);
                }

                try
                {
                    Stability.EulerLoad(1.0, 1.0, -1.0);
                    throw new InvalidOperationException("no error");
                }
                catch (StabilityException)
                {
                }
            }
        })).ToArray();
        Task.WaitAll(tasks);
    }

    // Compile-only proof: no cast is needed, and no call is ambiguous with the Measured overloads.
    private static void PlainCalls()
    {
        double a = 200000.0;
        double b = 8.0;
        double c = 4.0;
        float fa = 200000.0f;
        float fb = 8.0f;
        float fc = 4.0f;
        double plain = Stability.EulerLoad(a, b, c);
        float single = Stability.EulerLoad(fa, fb, fc);
        PlateResult<double> plate = Stability.PlateKCompression(1.3);
        PlateResult<float> plateSingle = Stability.PlateKCompression(1.3f);
        float viaInt = Stability.EulerLoad(1, 1, 1);
        UncertainResult measured = Stability.EulerLoad(Measured.Exact(a), Measured.Exact(b), Measured.Exact(c));
        Check(BitConverter.DoubleToInt64Bits(plain) == BitConverter.DoubleToInt64Bits(measured.Value), "value bits");
        Check(single > 0 && plate.K > 0 && plateSingle.K > 0 && viaInt > 0, "plain results");
        Check(BitConverter.DoubleToInt64Bits(plain) == BitConverter.DoubleToInt64Bits(Stability.EulerLoad(a, b, c)), "plain bits");
    }

    private static MethodInfo? FindMeasured(string function, int arity)
    {
        return typeof(Stability).GetMethods(BindingFlags.Public | BindingFlags.Static)
            .FirstOrDefault(m => m.Name == Pascal(function) && m.GetParameters().Length == arity
                && m.GetParameters().All(p => p.ParameterType == typeof(Measured)));
    }

    private static UncertainResult First(object result)
    {
        return result as UncertainResult
            ?? (UncertainResult)result.GetType().GetProperties().First(p => p.PropertyType == typeof(UncertainResult)).GetValue(result)!;
    }

    private static void UncertainReplay(string root)
    {
        int count = 0;
        foreach (string line in File.ReadAllLines(Path.Combine(root, "tests", "data", "uncertain_reference.tsv")))
        {
            if (line.StartsWith('#') || line.StartsWith("function", StringComparison.Ordinal))
            {
                continue;
            }

            string[] f = line.Split('\t');
            double[] values = f[1].Split(',').Select(Number).ToArray();
            double[] devs = f[2].Split(',').Select(Number).ToArray();
            double[] gradient = f[4].Split(',').Select(Number).ToArray();
            double expected = Number(f[5]);
            bool linked = f[3] == "linked";
            UncertainResult result;
            if (linked)
            {
                double[] ones = Enumerable.Repeat(1.0, values.Length * values.Length).ToArray();
                result = Stability.Propagate(f[0], f[0] is "plate_k_compression" or "euler_load_foundation" ? 2 : 1, values, devs, ones)[0];
            }
            else
            {
                MethodInfo method = FindMeasured(f[0], values.Length) ?? throw new InvalidOperationException("no overload " + f[0]);
                object[] args = values.Select((v, i) => (object)new Measured(v, devs[i])).ToArray();
                result = First(method.Invoke(null, args)!);
            }

            object plainResult = Invoke(new[] { f[0], "", "", f[1], "0", "-" }, false);
            Check(BitConverter.DoubleToInt64Bits(Value(plainResult, 0)) == BitConverter.DoubleToInt64Bits(result.Value), "value bits: " + f[0]);
            for (int i = 0; i < gradient.Length; i++)
            {
                Check(Math.Abs(result.Gradient[i] - gradient[i]) <= 1e-9 * Math.Max(Math.Abs(gradient[i]), 1e-200), "gradient: " + f[0] + " " + i);
            }

            double scale = gradient.Zip(devs, (g, u) => Math.Abs(g * u)).Sum();
            Check(Math.Abs(result.StdDev - expected) <= 1e-9 * Math.Max(scale, expected), "std_dev: " + f[0] + " " + result.StdDev + " vs " + expected);
            count++;
        }

        Check(count == 162, "row count " + count);
        Console.WriteLine("uncertain replay: " + count);
    }

    private static void UncertainBehavior()
    {
        UncertainResult near = Stability.EulerLoad(new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 2.5));
        Check(near.Warnings.Count == 1 && near.Warnings[0] == "near_limit: lEff", "warning " + string.Join(";", near.Warnings));
        Check(near.ToString().Contains("near_limit: lEff", StringComparison.Ordinal), "ToString shows the warning");
        UncertainResult exact = Stability.EulerLoad(Measured.Exact(1.0), Measured.Exact(1.0), Measured.Exact(1.0));
        Check(exact.StdDev == 0.0 && exact.Warnings.Count == 0, "exact inputs");
        foreach (double bad in new[] { -1.0, double.NaN, double.PositiveInfinity })
        {
            StabilityException e = Assert<StabilityException>(() => Stability.EulerLoad(new Measured(1.0, bad), Measured.Exact(1.0), Measured.Exact(1.0)));
            Check(e.Field == "std_dev", "std_dev field " + e.Field);
            Check(Assert<StabilityException>(() => new Measured(1.0, bad).Check()).Field == "std_dev", "Check");
        }

        StabilityException outside = Assert<StabilityException>(() => Stability.EulerLoad(Measured.Exact(1.0), Measured.Exact(1.0), Measured.Exact(0.0)));
        Check(outside.Kind == StabilityErrorKind.InvalidInput && outside.Field == "l_eff", "nominal outside the range");
        PlateUncertain jump = Stability.PlateKCompression(new Measured(Math.Sqrt(2.0), 0.01));
        Check(jump.K.IsAvailable && !jump.M.IsAvailable, "jump in the half-wave count");
        StabilityException read = Assert<StabilityException>(() => _ = jump.M.Value);
        Check(read.Kind == StabilityErrorKind.Unavailable && read.Reason.Length > 0, "unavailable read");
        Assert<ArgumentException>(() => Stability.Propagate("no_such_function", 1, new[] { 1.0 }, new[] { 0.0 }, default));
    }

    private static string[] ExampleLines()
    {
        double plain = Stability.EulerLoad(200000.0, 8.0, 4.0);
        UncertainResult result = Stability.EulerLoad(new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 0.0004));
        UncertainResult near = Stability.EulerLoad(new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 2.5));
        return
        [
            "Plain: " + plain.ToString("F3", CultureInfo.InvariantCulture),
            "Uncertain: " + result.Value.ToString("F3", CultureInfo.InvariantCulture) + " +/- " + result.StdDev.ToString("F3", CultureInfo.InvariantCulture),
            "Warning: " + near.Warnings[0],
        ];
    }

    // The README block after the marker must equal the output of ExampleLines, and the code of the example must be on the page.
    private static void ReadmeExample(string root)
    {
        string[] page = File.ReadAllLines(Path.Combine(root, "csharp", "README.md"));
        int mark = Array.IndexOf(page, "<!-- expected output of the uncertain example -->");
        Check(mark >= 0 && page[mark + 1] == "```text", "marker");
        string[] shown = page.Skip(mark + 2).TakeWhile(l => l != "```").ToArray();
        string[] actual = ExampleLines();
        Check(shown.SequenceEqual(actual), "README output differs: " + string.Join("|", actual));
        string text = string.Join("\n", page);
        Check(text.Contains("new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 0.0004)", StringComparison.Ordinal), "example code");
    }
}
