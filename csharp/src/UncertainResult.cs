using System;
using System.Collections.Generic;
using System.Globalization;

namespace RiceMath.Stability;

/// <summary>
/// One output of a call with measured numbers. An output that is unavailable has no value:
/// to read <see cref="Value"/>, <see cref="StdDev"/> or <see cref="Gradient"/> throws <see cref="StabilityException"/>.
/// </summary>
public sealed class UncertainResult
{
    private const int NearLimit = 1;
    private const int Unavailable = 2;

    private readonly double value;
    private readonly double stdDev;
    private readonly double[] gradient;
    private readonly string reason;

    internal UncertainResult(double value, double stdDev, double[] gradient, int note, string[]? names)
    {
        this.value = value;
        this.stdDev = stdDev;
        this.gradient = gradient;
        int kind = note & 255;
        int position = (note >> 8) - 1;
        string input = position >= 0 && names != null && position < names.Length ? names[position]
            : position >= 0 ? "input " + position.ToString(CultureInfo.InvariantCulture) : string.Empty;
        IsAvailable = kind != Unavailable;
        reason = IsAvailable ? string.Empty
            : input.Length > 0 ? "jump at a seam near " + input : "jump at a seam";
        Warnings = kind == NearLimit
            ? [input.Length > 0 ? "near_limit: " + input : "near_limit"]
            : [];
    }

    /// <summary>Gets a value that tells whether the output has a value. It is false for a jump at a seam.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the reason that the output is unavailable, or an empty string.</summary>
    public string Reason => reason;

    /// <summary>Gets the warnings of the result: one near_limit text that names the input, or none.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <summary>Gets the output value. It has the same bits as the value of the plain call.</summary>
    /// <exception cref="StabilityException">The output is unavailable.</exception>
    public double Value => Require(value);

    /// <summary>Gets the standard uncertainty of the output.</summary>
    /// <exception cref="StabilityException">The output is unavailable.</exception>
    public double StdDev => Require(stdDev);

    /// <summary>Gets the partial derivatives of the output, one for each input in the order of the plain call.</summary>
    /// <exception cref="StabilityException">The output is unavailable.</exception>
    public IReadOnlyList<double> Gradient
    {
        get
        {
            Require(0.0);
            return Array.AsReadOnly(gradient);
        }
    }

    /// <summary>Returns the value, the standard uncertainty and the warnings as text.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        if (!IsAvailable)
        {
            return "unavailable: " + reason;
        }

        string text = value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture);
        return Warnings.Count == 0 ? text : text + " [" + string.Join("; ", Warnings) + "]";
    }

    private double Require(double number)
    {
        if (!IsAvailable)
        {
            throw StabilityException.ForBinding(StabilityErrorKind.Unavailable, string.Empty, reason);
        }

        return number;
    }
}

/// <summary>Result of an uncertain plate coefficient call: coefficient and half-wave count.</summary>
/// <param name="K">The coefficient.</param>
/// <param name="M">The half-wave count.</param>
public sealed record PlateUncertain(UncertainResult K, UncertainResult M);

/// <summary>Result of an uncertain foundation call: critical load and mode number.</summary>
/// <param name="Load">The critical load.</param>
/// <param name="Mode">The mode number.</param>
public sealed record FoundationUncertain(UncertainResult Load, UncertainResult Mode);

/// <summary>Result of an uncertain stability functions call: the two coefficients s and c.</summary>
/// <param name="S">The coefficient s.</param>
/// <param name="C">The coefficient c.</param>
public sealed record StabilityFunctionsUncertain(UncertainResult S, UncertainResult C);
