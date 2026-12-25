using System;
using System.Text;

namespace RiceMath.Stability;

/// <summary>The kind of error that the C library reports.</summary>
public enum StabilityErrorKind
{
    /// <summary>An input is outside its limits.</summary>
    InvalidInput = 1,

    /// <summary>An input or a result is not finite.</summary>
    NotFinite = 2,

    /// <summary>An iterative solve did not converge.</summary>
    NotConverged = 3,

    /// <summary>A pointer was null.</summary>
    NullPointer = 4,

    /// <summary>The C library caught an internal panic.</summary>
    Panic = 5,

    /// <summary>Any other error.</summary>
    UnknownError = 6,

    /// <summary>Every output lost its uncertainty at a jump of a seam.</summary>
    Jump = 7,

    /// <summary>An output that is unavailable was read (raised by the binding, not a C status).</summary>
    Unavailable = 8,
}

/// <summary>The one exception of the library. It carries the error detail of the C library.</summary>
public sealed class StabilityException : Exception
{
    internal StabilityException(
        StabilityErrorKind kind,
        int position,
        string field,
        string reason,
        uint set,
        ulong expected,
        ulong found,
        ulong index,
        double expectedValue,
        double foundValue)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        Position = position;
        Field = field;
        Reason = reason;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
    }

    /// <summary>Gets the error kind.</summary>
    public StabilityErrorKind Kind { get; }

    /// <summary>Gets the zero-based C argument position, or -1 when there is none.</summary>
    public int Position { get; }

    /// <summary>Gets the name of the input at fault, or an empty string.</summary>
    public string Field { get; }

    /// <summary>Gets the plain reason text.</summary>
    public string Reason { get; }

    /// <summary>Gets the bit mask of the detail fields that are set: 1 Expected, 2 Found, 4 Index, 8 ExpectedValue, 16 FoundValue.</summary>
    public uint Set { get; }

    /// <summary>Gets an expected count, valid when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>Gets a found count, valid when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>Gets an index, valid when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>Gets an expected value, valid when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets a found value, valid when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }

    internal static StabilityException ForBinding(StabilityErrorKind kind, string field, string reason)
    {
        return new StabilityException(kind, -1, field, reason, 0, 0, 0, 0, 0.0, 0.0);
    }

    internal static unsafe StabilityException FromNative(int code, in Detail detail)
    {
        int kindNumber = Native.rm_stability_error_kind(code);
        StabilityErrorKind kind = (code & 255) == 7 ? StabilityErrorKind.Jump
            : kindNumber is >= 1 and <= 6 ? (StabilityErrorKind)kindNumber : StabilityErrorKind.UnknownError;
        int position = (code >> 8) - 1;
        string field;
        string reason;
        fixed (byte* f = detail.Field)
        {
            field = Text(f, 32);
        }

        fixed (byte* r = detail.Reason)
        {
            reason = Text(r, 128);
        }

        return new StabilityException(
            kind, position, field, reason, detail.Set, detail.Expected, detail.Found, detail.Index, detail.ExpectedValue, detail.FoundValue);
    }

    private static unsafe string Text(byte* start, int max)
    {
        int length = 0;
        while (length < max && start[length] != 0)
        {
            length++;
        }

        return Encoding.UTF8.GetString(start, length);
    }

    private static string Describe(StabilityErrorKind kind, string field, string reason)
    {
        string head = kind.ToString();
        if (field.Length > 0)
        {
            head += ": " + field;
        }

        return reason.Length > 0 ? head + ": " + reason : head;
    }
}
