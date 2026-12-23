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
}
