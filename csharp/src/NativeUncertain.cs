// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Beams;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_beams_reactions_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_reactions_propagate(uint kind, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_at_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_at_propagate(uint kind, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_extremes_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_extremes_propagate(uint kind, double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_a_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_a_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_b_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_b_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_shear_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_shear_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_moment_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_moment_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_deflection_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_deflection_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_slope_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_slope_propagate(double* value, double* stdDev, double* corr, double* outValue, double* outStdDev, int* outNote, double* outGrad, NDetail* detail);
}
