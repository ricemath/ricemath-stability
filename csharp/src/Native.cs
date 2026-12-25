using System;
using System.IO;
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Stability;

internal static partial class Native
{
    internal const string Name = "ricemath_stability_capi";
    internal const string Variable = "RICEMATH_STABILITY_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static IntPtr Handle()
    {
        return Resolve(Name, typeof(Native).Assembly, null);
    }

    internal static string FileName()
    {
        if (OperatingSystem.IsWindows())
        {
            return Name + ".dll";
        }

        return OperatingSystem.IsMacOS() ? "lib" + Name + ".dylib" : "lib" + Name + ".so";
    }

    private static string RuntimeId()
    {
        string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
        string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
        return os + "-" + arch;
    }

    private static IntPtr Resolve(string libraryName, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (libraryName != Name)
        {
            return IntPtr.Zero;
        }

        string file = FileName();
        string? configured = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(configured) && NativeLibrary.TryLoad(configured, out IntPtr fromVariable))
        {
            return fromVariable;
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", RuntimeId(), "native", file);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr fromPackage))
        {
            return fromPackage;
        }

        if (NativeLibrary.TryLoad(file, assembly, searchPath, out IntPtr fromSystem))
        {
            return fromSystem;
        }

        throw new DllNotFoundException(
            "Cannot load the C library. Set the environment variable " + Variable + " to the full path of the file " + file + ".");
    }
}
