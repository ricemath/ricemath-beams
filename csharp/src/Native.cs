// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Beams;

[InlineArray(32)]
internal struct Bytes32
{
    private byte element;
}

[InlineArray(128)]
internal struct Bytes128
{
    private byte element;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NDetail
{
    public int Code;
    public uint Set;
    public ulong Expected;
    public ulong Found;
    public ulong Index;
    public double ExpectedValue;
    public double FoundValue;
    public Bytes32 Field;
    public Bytes128 Reason;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NLoadedBeam
{
    public double Length;
    public uint Supports;
    public Load* Loads;
    public nuint Count;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NStiffnessSpan
{
    public double Length;
    public double E;
    public double I;
    public Load* Loads;
    public nuint Count;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NLoadedBeamF32
{
    public float Length;
    public uint Supports;
    public LoadF32* Loads;
    public nuint Count;
}

[StructLayout(LayoutKind.Sequential)]
internal unsafe struct NStiffnessSpanF32
{
    public float Length;
    public float E;
    public float I;
    public LoadF32* Loads;
    public nuint Count;
}

internal static unsafe partial class Native
{
    internal const string Library = "ricemath_beams_capi";

    [LibraryImport(Library, EntryPoint = "rm_beams_reactions")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_reactions(Beam* beam, BeamReactions* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_at")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_at(Beam* beam, double x, double e, double i, BeamResponse* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_extremes")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_extremes(Beam* beam, double e, double i, BeamExtremes* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_search_extremes")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_search_extremes(Beam* beam, double e, double i, double* couples, nuint count, BeamExtremes* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_reactions_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_reactions_f32(BeamF32* beam, BeamReactionsF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_at_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_at_f32(BeamF32* beam, float x, float e, float i, BeamResponseF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_extremes_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_extremes_f32(BeamF32* beam, float e, float i, BeamExtremesF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_search_extremes_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_search_extremes_f32(BeamF32* beam, float e, float i, float* couples, nuint count, BeamExtremesF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_loaded_reactions")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_loaded_reactions(NLoadedBeam* beam, BeamReactions* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_loaded_at")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_loaded_at(NLoadedBeam* beam, double x, double e, double i, BeamResponse* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_loaded_extremes")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_loaded_extremes(NLoadedBeam* beam, double e, double i, BeamExtremes* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_loaded_reactions_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_loaded_reactions_f32(NLoadedBeamF32* beam, BeamReactionsF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_loaded_at_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_loaded_at_f32(NLoadedBeamF32* beam, float x, float e, float i, BeamResponseF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_loaded_extremes_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_loaded_extremes_f32(NLoadedBeamF32* beam, float e, float i, BeamExtremesF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_a")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_a(double span, double load_x, double* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_b")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_b(double span, double load_x, double* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_shear")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_shear(double span, double section, double load_x, double* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_moment")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_moment(double span, double section, double load_x, double* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_a_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_a_f32(float span, float load_x, float* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_reaction_b_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_reaction_b_f32(float span, float load_x, float* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_shear_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_shear_f32(float span, float section, float load_x, float* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_moment_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_moment_f32(float span, float section, float load_x, float* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_stiffness_solve")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_stiffness_solve(NStiffnessSpan* spans, nuint n, uint* supports, nuint support_count, SpanSolution* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_stiffness_at")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_stiffness_at(NStiffnessSpan* spans, nuint n, uint* supports, nuint support_count, nuint span, double x, BeamResponse* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_stiffness_solve_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_stiffness_solve_f32(NStiffnessSpanF32* spans, nuint n, uint* supports, nuint support_count, SpanSolutionF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_stiffness_at_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_stiffness_at_f32(NStiffnessSpanF32* spans, nuint n, uint* supports, nuint support_count, nuint span, float x, BeamResponseF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_moving_max_moment_at")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_moving_max_moment_at(double span, double section, double* axles, nuint axle_count, double* spacings, nuint spacing_count, MovingMoment* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_moving_max_moment")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_moving_max_moment(double span, double* axles, nuint axle_count, double* spacings, nuint spacing_count, MovingMoment* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_moving_max_moment_at_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_moving_max_moment_at_f32(float span, float section, float* axles, nuint axle_count, float* spacings, nuint spacing_count, MovingMomentF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_moving_max_moment_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_moving_max_moment_f32(float span, float* axles, nuint axle_count, float* spacings, nuint spacing_count, MovingMomentF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_continuous_span_ends")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_continuous_span_ends(SpanLoad* spans, nuint n, SpanEnds* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_continuous_at")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_continuous_at(SpanLoad* spans, nuint n, nuint span, double x, double e, double i, BeamResponse* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_continuous_span_ends_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_continuous_span_ends_f32(SpanLoadF32* spans, nuint n, SpanEndsF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_continuous_at_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_continuous_at_f32(SpanLoadF32* spans, nuint n, nuint span, float x, float e, float i, BeamResponseF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_beam_check")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_beam_check(double length, int case_kind, double a, double load, double e, double i, double extreme_fibre, NBeamCheck* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_beam_check_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_beam_check_f32(float length, int case_kind, float a, float load, float e, float i, float extreme_fibre, NBeamCheckF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_deflection")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_deflection(double span, double section, double load_x, double e, double i, double* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_slope")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_slope(double span, double section, double load_x, double e, double i, double* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_continuous_extremes")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_continuous_extremes(SpanLoad* spans, nuint n, double e, double i, BeamExtremes* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_deflection_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_deflection_f32(float span, float section, float load_x, float e, float i, float* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_influence_slope_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_influence_slope_f32(float span, float section, float load_x, float e, float i, float* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_continuous_extremes_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_continuous_extremes_f32(SpanLoadF32* spans, nuint n, float e, float i, BeamExtremesF32* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_error_kind")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_error_kind(int code);

    [LibraryImport(Library, EntryPoint = "rm_beams_error_kind_name")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nint rm_beams_error_kind_name(int code);

    [LibraryImport(Library, EntryPoint = "rm_beams_status_name")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nint rm_beams_status_name(int status);

    [LibraryImport(Library, EntryPoint = "rm_beams_kind_name")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nint rm_beams_kind_name(uint kind);

    [LibraryImport(Library, EntryPoint = "rm_beams_version")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial nint rm_beams_version();

}
