// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Runtime.InteropServices;

namespace RiceMath.Beams;

/// <summary>The functions of the library. Each function with a float form has an overload with the F32 types.</summary>
public static unsafe partial class BeamMath
{
    private static void Check(int status, NDetail detail)
    {
        if (status != 0)
        {
            throw BeamsException.From(status, detail);
        }
    }

    /// <summary>The version of the C library.</summary>
    public static string Version() => Marshal.PtrToStringUTF8(Native.rm_beams_version()) ?? string.Empty;

    /// <summary>The name of a beam kind.</summary>
    public static string KindName(BeamKind kind) => Marshal.PtrToStringUTF8(Native.rm_beams_kind_name((uint)kind)) ?? string.Empty;

    /// <summary>The support forces and moments of a beam.</summary>
    public static BeamReactions Reactions(Beam beam)
    {
        BeamReactions result = default;
        NDetail d = default;
        Check(Native.rm_beams_reactions(&beam, &result, &d), d);
        return result;
    }

    /// <summary>Shear, moment, slope and deflection at x.</summary>
    public static BeamResponse At(Beam beam, double x, double e, double i)
    {
        BeamResponse result = default;
        NDetail d = default;
        Check(Native.rm_beams_at(&beam, x, e, i, &result, &d), d);
        return result;
    }

    /// <summary>The extreme moment and deflection of a beam.</summary>
    public static BeamExtremes Extremes(Beam beam, double e, double i)
    {
        BeamExtremes result = default;
        NDetail d = default;
        Check(Native.rm_beams_extremes(&beam, e, i, &result, &d), d);
        return result;
    }

    /// <summary>The extremes of a beam with couples at the ends.</summary>
    public static BeamExtremes SearchExtremes(Beam beam, double e, double i, ReadOnlySpan<double> couples)
    {
        BeamExtremes result = default;
        NDetail d = default;
        fixed (double* c = couples)
        {
            Check(Native.rm_beams_search_extremes(&beam, e, i, c, (nuint)couples.Length, &result, &d), d);
        }

        return result;
    }

    /// <summary>The support forces of a beam with loads.</summary>
    public static BeamReactions LoadedReactions(double length, SupportCode supports, ReadOnlySpan<Load> loads)
    {
        BeamReactions result = default;
        NDetail d = default;
        fixed (Load* p = loads)
        {
            var beam = new NLoadedBeam { Length = length, Supports = (uint)supports, Loads = p, Count = (nuint)loads.Length };
            Check(Native.rm_beams_loaded_reactions(&beam, &result, &d), d);
        }

        return result;
    }

    /// <summary>Shear, moment, slope and deflection of a beam with loads.</summary>
    public static BeamResponse LoadedAt(double length, SupportCode supports, ReadOnlySpan<Load> loads, double x, double e, double i)
    {
        BeamResponse result = default;
        NDetail d = default;
        fixed (Load* p = loads)
        {
            var beam = new NLoadedBeam { Length = length, Supports = (uint)supports, Loads = p, Count = (nuint)loads.Length };
            Check(Native.rm_beams_loaded_at(&beam, x, e, i, &result, &d), d);
        }

        return result;
    }

    /// <summary>The extremes of a beam with loads.</summary>
    public static BeamExtremes LoadedExtremes(double length, SupportCode supports, ReadOnlySpan<Load> loads, double e, double i)
    {
        BeamExtremes result = default;
        NDetail d = default;
        fixed (Load* p = loads)
        {
            var beam = new NLoadedBeam { Length = length, Supports = (uint)supports, Loads = p, Count = (nuint)loads.Length };
            Check(Native.rm_beams_loaded_extremes(&beam, e, i, &result, &d), d);
        }

        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static double InfluenceReactionA(double span, double loadX)
    {
        double result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_reaction_a(span, loadX, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static double InfluenceReactionB(double span, double loadX)
    {
        double result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_reaction_b(span, loadX, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static double InfluenceShear(double span, double section, double loadX)
    {
        double result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_shear(span, section, loadX, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static double InfluenceMoment(double span, double section, double loadX)
    {
        double result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_moment(span, section, loadX, &result, &d), d);
        return result;
    }

    /// <summary>The whole check of one beam: reactions, largest shear, extremes, stress and span ratio. <paramref name="caseKind"/> is 0 to 7 (RM_BEAMS_CASE_*); <paramref name="a"/> is used by the point cases only.</summary>
    public static BeamCheckResult BeamCheck(double length, int caseKind, double a, double load, double e, double i, double extremeFibre)
    {
        NBeamCheck r = default;
        NDetail d = default;
        Check(Native.rm_beams_beam_check(length, caseKind, a, load, e, i, extremeFibre, &r, &d), d);
        return new BeamCheckResult(r.ForceA, r.ForceB, r.MomentA, r.MomentB, r.LargestShear, r.MomentValue, r.MomentX, r.DeflectionValue, r.DeflectionX, r.Stress, r.HasSpanRatio != 0 ? r.SpanRatio : null);
    }

    /// <summary>The single precision form of BeamCheck.</summary>
    public static BeamCheckResultF32 BeamCheck(float length, int caseKind, float a, float load, float e, float i, float extremeFibre)
    {
        NBeamCheckF32 r = default;
        NDetail d = default;
        Check(Native.rm_beams_beam_check_f32(length, caseKind, a, load, e, i, extremeFibre, &r, &d), d);
        return new BeamCheckResultF32(r.ForceA, r.ForceB, r.MomentA, r.MomentB, r.LargestShear, r.MomentValue, r.MomentX, r.DeflectionValue, r.DeflectionX, r.Stress, r.HasSpanRatio != 0 ? r.SpanRatio : null);
    }

    /// <summary>An influence-line value.</summary>
    public static double InfluenceDeflection(double span, double section, double loadX, double e, double i)
    {
        double result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_deflection(span, section, loadX, e, i, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static double InfluenceSlope(double span, double section, double loadX, double e, double i)
    {
        double result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_slope(span, section, loadX, e, i, &result, &d), d);
        return result;
    }

    private static GCHandle[] PinLoads(StiffnessSpan[] spans, NStiffnessSpan[] native)
    {
        var handles = new GCHandle[spans.Length];
        for (int k = 0; k < spans.Length; k++)
        {
            var loads = spans[k].Loads ?? [];
            native[k].Length = spans[k].Length;
            native[k].E = spans[k].E;
            native[k].I = spans[k].I;
            native[k].Count = (nuint)loads.Length;
            if (loads.Length > 0)
            {
                handles[k] = GCHandle.Alloc(loads, GCHandleType.Pinned);
                native[k].Loads = (Load*)handles[k].AddrOfPinnedObject();
            }
        }

        return handles;
    }

    private static void Unpin(GCHandle[] handles)
    {
        foreach (var h in handles)
        {
            if (h.IsAllocated)
            {
                h.Free();
            }
        }
    }

    /// <summary>The solution of a beam with 1 to 16 spans.</summary>
    public static SpanSolution StiffnessSolve(StiffnessSpan[] spans, ReadOnlySpan<NodeSupport> supports)
    {
        ArgumentNullException.ThrowIfNull(spans);
        SpanSolution result = default;
        NDetail d = default;
        var native = new NStiffnessSpan[spans.Length];
        var handles = PinLoads(spans, native);
        try
        {
            fixed (NStiffnessSpan* sp = native)
            fixed (NodeSupport* ns = supports)
            {
                Check(Native.rm_beams_stiffness_solve(sp, (nuint)spans.Length, (uint*)ns, (nuint)supports.Length, &result, &d), d);
            }
        }
        finally
        {
            Unpin(handles);
        }

        return result;
    }

    /// <summary>Shear, moment, slope and deflection at x in one span.</summary>
    public static BeamResponse StiffnessAt(StiffnessSpan[] spans, ReadOnlySpan<NodeSupport> supports, int span, double x)
    {
        ArgumentNullException.ThrowIfNull(spans);
        ArgumentOutOfRangeException.ThrowIfNegative(span);
        BeamResponse result = default;
        NDetail d = default;
        var native = new NStiffnessSpan[spans.Length];
        var handles = PinLoads(spans, native);
        try
        {
            fixed (NStiffnessSpan* sp = native)
            fixed (NodeSupport* ns = supports)
            {
                Check(Native.rm_beams_stiffness_at(sp, (nuint)spans.Length, (uint*)ns, (nuint)supports.Length, (nuint)span, x, &result, &d), d);
            }
        }
        finally
        {
            Unpin(handles);
        }

        return result;
    }

    /// <summary>The largest moment at one section for axle loads and spacings.</summary>
    public static MovingMoment MovingMaxMomentAt(double span, double section, ReadOnlySpan<double> axles, ReadOnlySpan<double> spacings)
    {
        MovingMoment result = default;
        NDetail d = default;
        fixed (double* a = axles)
        fixed (double* s = spacings)
        {
            Check(Native.rm_beams_moving_max_moment_at(span, section, a, (nuint)axles.Length, s, (nuint)spacings.Length, &result, &d), d);
        }

        return result;
    }

    /// <summary>The largest moment anywhere for axle loads and spacings.</summary>
    public static MovingMoment MovingMaxMoment(double span, ReadOnlySpan<double> axles, ReadOnlySpan<double> spacings)
    {
        MovingMoment result = default;
        NDetail d = default;
        fixed (double* a = axles)
        fixed (double* s = spacings)
        {
            Check(Native.rm_beams_moving_max_moment(span, a, (nuint)axles.Length, s, (nuint)spacings.Length, &result, &d), d);
        }

        return result;
    }

    /// <summary>The end moments and shears of each span of a continuous beam.</summary>
    public static SpanEnds[] ContinuousSpanEnds(ReadOnlySpan<SpanLoad> spans)
    {
        var result = new SpanEnds[spans.Length];
        NDetail d = default;
        SpanLoad emptyIn = default;
        SpanEnds emptyOut = default;
        fixed (SpanLoad* p0 = spans)
        fixed (SpanEnds* o0 = result)
        {
            // An empty slice has a null address; give the library a valid one so it reports its own error.
            SpanLoad* p = spans.Length == 0 ? &emptyIn : p0;
            SpanEnds* o = spans.Length == 0 ? &emptyOut : o0;
            Check(Native.rm_beams_continuous_span_ends(p, (nuint)spans.Length, o, &d), d);
        }

        return result;
    }

    /// <summary>Shear, moment, slope and deflection at x in one span of a continuous beam.</summary>
    public static BeamResponse ContinuousAt(ReadOnlySpan<SpanLoad> spans, int span, double x, double e, double i)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(span);
        BeamResponse result = default;
        NDetail d = default;
        fixed (SpanLoad* p = spans)
        {
            Check(Native.rm_beams_continuous_at(p, (nuint)spans.Length, (nuint)span, x, e, i, &result, &d), d);
        }

        return result;
    }

    /// <summary>The extremes of each span of a continuous beam.</summary>
    public static BeamExtremes[] ContinuousExtremes(ReadOnlySpan<SpanLoad> spans, double e, double i)
    {
        var result = new BeamExtremes[spans.Length];
        NDetail d = default;
        fixed (SpanLoad* p = spans)
        fixed (BeamExtremes* o = result)
        {
            Check(Native.rm_beams_continuous_extremes(p, (nuint)spans.Length, e, i, o, &d), d);
        }

        return result;
    }

    /// <summary>The support forces and moments of a beam.</summary>
    public static BeamReactionsF32 Reactions(BeamF32 beam)
    {
        BeamReactionsF32 result = default;
        NDetail d = default;
        Check(Native.rm_beams_reactions_f32(&beam, &result, &d), d);
        return result;
    }

    /// <summary>Shear, moment, slope and deflection at x.</summary>
    public static BeamResponseF32 At(BeamF32 beam, float x, float e, float i)
    {
        BeamResponseF32 result = default;
        NDetail d = default;
        Check(Native.rm_beams_at_f32(&beam, x, e, i, &result, &d), d);
        return result;
    }

    /// <summary>The extreme moment and deflection of a beam.</summary>
    public static BeamExtremesF32 Extremes(BeamF32 beam, float e, float i)
    {
        BeamExtremesF32 result = default;
        NDetail d = default;
        Check(Native.rm_beams_extremes_f32(&beam, e, i, &result, &d), d);
        return result;
    }

    /// <summary>The extremes of a beam with couples at the ends.</summary>
    public static BeamExtremesF32 SearchExtremes(BeamF32 beam, float e, float i, ReadOnlySpan<float> couples)
    {
        BeamExtremesF32 result = default;
        NDetail d = default;
        fixed (float* c = couples)
        {
            Check(Native.rm_beams_search_extremes_f32(&beam, e, i, c, (nuint)couples.Length, &result, &d), d);
        }

        return result;
    }

    /// <summary>The support forces of a beam with loads.</summary>
    public static BeamReactionsF32 LoadedReactions(float length, SupportCode supports, ReadOnlySpan<LoadF32> loads)
    {
        BeamReactionsF32 result = default;
        NDetail d = default;
        fixed (LoadF32* p = loads)
        {
            var beam = new NLoadedBeamF32 { Length = length, Supports = (uint)supports, Loads = p, Count = (nuint)loads.Length };
            Check(Native.rm_beams_loaded_reactions_f32(&beam, &result, &d), d);
        }

        return result;
    }

    /// <summary>Shear, moment, slope and deflection of a beam with loads.</summary>
    public static BeamResponseF32 LoadedAt(float length, SupportCode supports, ReadOnlySpan<LoadF32> loads, float x, float e, float i)
    {
        BeamResponseF32 result = default;
        NDetail d = default;
        fixed (LoadF32* p = loads)
        {
            var beam = new NLoadedBeamF32 { Length = length, Supports = (uint)supports, Loads = p, Count = (nuint)loads.Length };
            Check(Native.rm_beams_loaded_at_f32(&beam, x, e, i, &result, &d), d);
        }

        return result;
    }

    /// <summary>The extremes of a beam with loads.</summary>
    public static BeamExtremesF32 LoadedExtremes(float length, SupportCode supports, ReadOnlySpan<LoadF32> loads, float e, float i)
    {
        BeamExtremesF32 result = default;
        NDetail d = default;
        fixed (LoadF32* p = loads)
        {
            var beam = new NLoadedBeamF32 { Length = length, Supports = (uint)supports, Loads = p, Count = (nuint)loads.Length };
            Check(Native.rm_beams_loaded_extremes_f32(&beam, e, i, &result, &d), d);
        }

        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static float InfluenceReactionA(float span, float loadX)
    {
        float result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_reaction_a_f32(span, loadX, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static float InfluenceReactionB(float span, float loadX)
    {
        float result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_reaction_b_f32(span, loadX, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static float InfluenceShear(float span, float section, float loadX)
    {
        float result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_shear_f32(span, section, loadX, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static float InfluenceMoment(float span, float section, float loadX)
    {
        float result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_moment_f32(span, section, loadX, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static float InfluenceDeflection(float span, float section, float loadX, float e, float i)
    {
        float result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_deflection_f32(span, section, loadX, e, i, &result, &d), d);
        return result;
    }

    /// <summary>An influence-line value.</summary>
    public static float InfluenceSlope(float span, float section, float loadX, float e, float i)
    {
        float result = default;
        NDetail d = default;
        Check(Native.rm_beams_influence_slope_f32(span, section, loadX, e, i, &result, &d), d);
        return result;
    }

    private static GCHandle[] PinLoads(StiffnessSpanF32[] spans, NStiffnessSpanF32[] native)
    {
        var handles = new GCHandle[spans.Length];
        for (int k = 0; k < spans.Length; k++)
        {
            var loads = spans[k].Loads ?? [];
            native[k].Length = spans[k].Length;
            native[k].E = spans[k].E;
            native[k].I = spans[k].I;
            native[k].Count = (nuint)loads.Length;
            if (loads.Length > 0)
            {
                handles[k] = GCHandle.Alloc(loads, GCHandleType.Pinned);
                native[k].Loads = (LoadF32*)handles[k].AddrOfPinnedObject();
            }
        }

        return handles;
    }

    private static void UnpinF32(GCHandle[] handles)
    {
        foreach (var h in handles)
        {
            if (h.IsAllocated)
            {
                h.Free();
            }
        }
    }

    /// <summary>The solution of a beam with 1 to 16 spans.</summary>
    public static SpanSolutionF32 StiffnessSolve(StiffnessSpanF32[] spans, ReadOnlySpan<NodeSupport> supports)
    {
        ArgumentNullException.ThrowIfNull(spans);
        SpanSolutionF32 result = default;
        NDetail d = default;
        var native = new NStiffnessSpanF32[spans.Length];
        var handles = PinLoads(spans, native);
        try
        {
            fixed (NStiffnessSpanF32* sp = native)
            fixed (NodeSupport* ns = supports)
            {
                Check(Native.rm_beams_stiffness_solve_f32(sp, (nuint)spans.Length, (uint*)ns, (nuint)supports.Length, &result, &d), d);
            }
        }
        finally
        {
            UnpinF32(handles);
        }

        return result;
    }

    /// <summary>Shear, moment, slope and deflection at x in one span.</summary>
    public static BeamResponseF32 StiffnessAt(StiffnessSpanF32[] spans, ReadOnlySpan<NodeSupport> supports, int span, float x)
    {
        ArgumentNullException.ThrowIfNull(spans);
        ArgumentOutOfRangeException.ThrowIfNegative(span);
        BeamResponseF32 result = default;
        NDetail d = default;
        var native = new NStiffnessSpanF32[spans.Length];
        var handles = PinLoads(spans, native);
        try
        {
            fixed (NStiffnessSpanF32* sp = native)
            fixed (NodeSupport* ns = supports)
            {
                Check(Native.rm_beams_stiffness_at_f32(sp, (nuint)spans.Length, (uint*)ns, (nuint)supports.Length, (nuint)span, x, &result, &d), d);
            }
        }
        finally
        {
            UnpinF32(handles);
        }

        return result;
    }

    /// <summary>The largest moment at one section for axle loads and spacings.</summary>
    public static MovingMomentF32 MovingMaxMomentAt(float span, float section, ReadOnlySpan<float> axles, ReadOnlySpan<float> spacings)
    {
        MovingMomentF32 result = default;
        NDetail d = default;
        fixed (float* a = axles)
        fixed (float* s = spacings)
        {
            Check(Native.rm_beams_moving_max_moment_at_f32(span, section, a, (nuint)axles.Length, s, (nuint)spacings.Length, &result, &d), d);
        }

        return result;
    }

    /// <summary>The largest moment anywhere for axle loads and spacings.</summary>
    public static MovingMomentF32 MovingMaxMoment(float span, ReadOnlySpan<float> axles, ReadOnlySpan<float> spacings)
    {
        MovingMomentF32 result = default;
        NDetail d = default;
        fixed (float* a = axles)
        fixed (float* s = spacings)
        {
            Check(Native.rm_beams_moving_max_moment_f32(span, a, (nuint)axles.Length, s, (nuint)spacings.Length, &result, &d), d);
        }

        return result;
    }

    /// <summary>The end moments and shears of each span of a continuous beam.</summary>
    public static SpanEndsF32[] ContinuousSpanEnds(ReadOnlySpan<SpanLoadF32> spans)
    {
        var result = new SpanEndsF32[spans.Length];
        NDetail d = default;
        SpanLoadF32 emptyIn = default;
        SpanEndsF32 emptyOut = default;
        fixed (SpanLoadF32* p0 = spans)
        fixed (SpanEndsF32* o0 = result)
        {
            // An empty slice has a null address; give the library a valid one so it reports its own error.
            SpanLoadF32* p = spans.Length == 0 ? &emptyIn : p0;
            SpanEndsF32* o = spans.Length == 0 ? &emptyOut : o0;
            Check(Native.rm_beams_continuous_span_ends_f32(p, (nuint)spans.Length, o, &d), d);
        }

        return result;
    }

    /// <summary>Shear, moment, slope and deflection at x in one span of a continuous beam.</summary>
    public static BeamResponseF32 ContinuousAt(ReadOnlySpan<SpanLoadF32> spans, int span, float x, float e, float i)
    {
        ArgumentOutOfRangeException.ThrowIfNegative(span);
        BeamResponseF32 result = default;
        NDetail d = default;
        fixed (SpanLoadF32* p = spans)
        {
            Check(Native.rm_beams_continuous_at_f32(p, (nuint)spans.Length, (nuint)span, x, e, i, &result, &d), d);
        }

        return result;
    }

    /// <summary>The extremes of each span of a continuous beam.</summary>
    public static BeamExtremesF32[] ContinuousExtremes(ReadOnlySpan<SpanLoadF32> spans, float e, float i)
    {
        var result = new BeamExtremesF32[spans.Length];
        NDetail d = default;
        fixed (SpanLoadF32* p = spans)
        fixed (BeamExtremesF32* o = result)
        {
            Check(Native.rm_beams_continuous_extremes_f32(p, (nuint)spans.Length, e, i, o, &d), d);
        }

        return result;
    }

}
