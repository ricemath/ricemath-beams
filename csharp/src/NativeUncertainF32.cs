// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Beams;

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_beams_reactions_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_reactions_f32_propagate(uint kind, float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_at_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_at_f32_propagate(uint kind, float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_extremes_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_extremes_f32_propagate(uint kind, float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_a_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_a_f32_propagate(float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_b_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_b_f32_propagate(float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_shear_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_shear_f32_propagate(float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_moment_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_moment_f32_propagate(float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_deflection_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_deflection_f32_propagate(float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_slope_f32_propagate")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_slope_f32_propagate(float* value, float* stdDev, float* corr, float* outValue, float* outStdDev, int* outNote, float* outGrad, NDetail* detail);
}
