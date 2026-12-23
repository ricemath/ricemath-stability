using System.Runtime.InteropServices;

namespace RiceMath.Stability;

/// <summary>Elastic stability functions of columns, beams and plates.</summary>
public static partial class Stability
{
    /// <summary>Returns the version of the loaded C library.</summary>
    /// <returns>The version text.</returns>
    public static string Version()
    {
        return Marshal.PtrToStringUTF8(Native.rm_stability_version()) ?? string.Empty;
    }

    /// <summary>Returns the name of the error kind of a C status code, such as invalid_input.</summary>
    /// <param name="code">A C status code.</param>
    /// <returns>The category name.</returns>
    public static string ErrorKindName(int code)
    {
        return Marshal.PtrToStringUTF8(Native.rm_stability_error_kind_name(code)) ?? string.Empty;
    }
}
