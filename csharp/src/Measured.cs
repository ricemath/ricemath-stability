using System;
using System.Globalization;

namespace RiceMath.Stability;

/// <summary>A measured number: a value and its standard uncertainty (std_dev, in the unit of the value).</summary>
/// <param name="Value">The nominal value.</param>
/// <param name="StdDev">The standard uncertainty. Zero means an exact input.</param>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>Returns an exact input: the standard uncertainty is zero.</summary>
    /// <param name="value">The exact value.</param>
    /// <returns>The measured number.</returns>
    public static Measured Exact(double value)
    {
        return new Measured(value, 0.0);
    }

    /// <summary>Checks the standard uncertainty. The C library makes the same check in each call.</summary>
    /// <exception cref="StabilityException">The standard uncertainty is negative, infinite or NaN.</exception>
    public void Check()
    {
        if (!(StdDev >= 0.0 && double.IsFinite(StdDev)))
        {
            throw StabilityException.ForBinding(StabilityErrorKind.InvalidInput, "std_dev", "must be finite and not less than 0");
        }
    }

    /// <summary>Returns the number as text, for example <c>200000 +/- 20</c>.</summary>
    /// <returns>The text.</returns>
    public override string ToString()
    {
        return Value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + StdDev.ToString("R", CultureInfo.InvariantCulture);
    }
}
