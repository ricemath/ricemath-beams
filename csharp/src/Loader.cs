// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Reflection;
using System.Runtime.InteropServices;

namespace RiceMath.Beams;

/// <summary>Finds the C library: the file named by RICEMATH_BEAMS_LIB, else the file of the package, else the system search.</summary>
internal static partial class Native
{
    internal const string Variable = "RICEMATH_BEAMS_LIB";

    static Native()
    {
        NativeLibrary.SetDllImportResolver(typeof(Native).Assembly, Resolve);
    }

    internal static string FileName =>
        OperatingSystem.IsWindows() ? "ricemath_beams_capi.dll"
        : OperatingSystem.IsMacOS() ? "libricemath_beams_capi.dylib"
        : "libricemath_beams_capi.so";

    private static string Rid
    {
        get
        {
            string os = OperatingSystem.IsWindows() ? "win" : OperatingSystem.IsMacOS() ? "osx" : "linux";
            string arch = RuntimeInformation.ProcessArchitecture == Architecture.Arm64 ? "arm64" : "x64";
            return os + "-" + arch;
        }
    }

    private static IntPtr Resolve(string name, Assembly assembly, DllImportSearchPath? searchPath)
    {
        if (name != Library)
        {
            return IntPtr.Zero;
        }

        string? path = Environment.GetEnvironmentVariable(Variable);
        if (!string.IsNullOrEmpty(path))
        {
            if (NativeLibrary.TryLoad(path, out IntPtr named))
            {
                return named;
            }

            throw Missing("the file named by " + Variable + " (" + path + ") could not be loaded");
        }

        string packaged = Path.Combine(AppContext.BaseDirectory, "runtimes", Rid, "native", FileName);
        if (File.Exists(packaged) && NativeLibrary.TryLoad(packaged, out IntPtr fromPackage))
        {
            return fromPackage;
        }

        if (NativeLibrary.TryLoad(FileName, assembly, searchPath, out IntPtr system))
        {
            return system;
        }

        throw Missing("no library was found in the package or in the system search");
    }

    private static DllNotFoundException Missing(string detail) =>
        new("The C library of ricemath-beams was not loaded: " + detail + ". Set the environment variable "
            + Variable + " to the full path of the file " + FileName + ".");
}
