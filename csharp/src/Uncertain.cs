using System;
using System.Runtime.InteropServices;

namespace RiceMath.Stability;

/// <summary>Elastic stability functions of columns, beams and plates.</summary>
public static partial class Stability
{
    /// <summary>
    /// Propagates uncertainty through one function of the C library that ends in _propagate.
    /// Output variance is the sum over i and j of g[i] g[j] u[i] u[j] r[i][j].
    /// </summary>
    /// <param name="function">The plain function name in snake case, for example <c>euler_load</c>.</param>
    /// <param name="outputs">The number of outputs of the function.</param>
    /// <param name="values">The input values in the order of the plain function.</param>
    /// <param name="stdDevs">The standard uncertainties, one for each value. Zero is an exact input.</param>
    /// <param name="correlation">A row-major n by n correlation matrix, or an empty span for the identity matrix.</param>
    /// <returns>One result for each output.</returns>
    /// <exception cref="StabilityException">The C library rejects the input, or every output is a jump.</exception>
    /// <exception cref="ArgumentException">The sizes do not agree or the function is not known.</exception>
    public static UncertainResult[] Propagate(
        string function,
        int outputs,
        ReadOnlySpan<double> values,
        ReadOnlySpan<double> stdDevs,
        ReadOnlySpan<double> correlation)
    {
        return Uncertain.Call(function, null, outputs, values, stdDevs, correlation);
    }
}

internal static unsafe class Uncertain
{
    internal static UncertainResult[] Run(string function, string[] names, int outputs, Measured[] inputs)
    {
        double[] values = new double[inputs.Length];
        double[] devs = new double[inputs.Length];
        for (int k = 0; k < inputs.Length; k++)
        {
            values[k] = inputs[k].Value;
            devs[k] = inputs[k].StdDev;
        }

        return Call(function, names, outputs, values, devs, default);
    }

    internal static UncertainResult[] Call(
        string function,
        string[]? names,
        int outputs,
        ReadOnlySpan<double> values,
        ReadOnlySpan<double> stdDevs,
        ReadOnlySpan<double> correlation)
    {
        int n = values.Length;
        if (stdDevs.Length != n)
        {
            throw new ArgumentException("stdDevs must have one entry for each value", nameof(stdDevs));
        }

        if (correlation.Length != 0 && correlation.Length != n * n)
        {
            throw new ArgumentException("correlation must be empty or n by n", nameof(correlation));
        }

        if (outputs < 1)
        {
            throw new ArgumentOutOfRangeException(nameof(outputs));
        }

        if (!NativeLibrary.TryGetExport(Native.Handle(), "rm_stability_" + function + "_propagate", out IntPtr export))
        {
            throw new ArgumentException("no propagate function for " + function, nameof(function));
        }

        double[] outValue = new double[outputs];
        double[] outStd = new double[outputs];
        int[] outNote = new int[outputs];
        double[] grad = new double[outputs * n];
        Detail detail = default;
        int code;
        fixed (double* v = values)
        fixed (double* s = stdDevs)
        fixed (double* c = correlation)
        fixed (double* ov = outValue)
        fixed (double* os = outStd)
        fixed (int* on = outNote)
        fixed (double* og = grad)
        {
            var call = (delegate* unmanaged[Cdecl]<double*, double*, double*, double*, double*, int*, double*, Detail*, int>)export;
            code = call(v, s, correlation.Length == 0 ? null : c, ov, os, on, og, &detail);
        }

        if (code != 0)
        {
            throw StabilityException.FromNative(code, in detail);
        }

        var results = new UncertainResult[outputs];
        for (int k = 0; k < outputs; k++)
        {
            results[k] = new UncertainResult(outValue[k], outStd[k], grad[(k * n)..((k + 1) * n)], outNote[k], names);
        }

        return results;
    }
}
