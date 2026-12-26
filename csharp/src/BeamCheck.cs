// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Runtime.CompilerServices;
using System.Runtime.InteropServices;

namespace RiceMath.Beams;

/// <summary>The case of <see cref="BeamMath.BeamCheck(double, BeamCase, double, double, double, double, double)"/>: one support layout with a point load or a uniform load.</summary>
public enum BeamCase
{
    /// <summary>Simple span, point load.</summary>
    SimplePoint = 0,
    /// <summary>Simple span, uniform load.</summary>
    SimpleUniform = 1,
    /// <summary>Cantilever, point load.</summary>
    CantileverPoint = 2,
    /// <summary>Cantilever, uniform load.</summary>
    CantileverUniform = 3,
    /// <summary>Fixed at both ends, point load.</summary>
    FixedPoint = 4,
    /// <summary>Fixed at both ends, uniform load.</summary>
    FixedUniform = 5,
    /// <summary>Propped cantilever, point load.</summary>
    ProppedPoint = 6,
    /// <summary>Propped cantilever, uniform load.</summary>
    ProppedUniform = 7,
}

/// <summary>The whole check of one beam. SpanRatio is null when the deflection is 0.</summary>
public readonly record struct BeamCheckResult(
    double ForceA, double ForceB, double MomentA, double MomentB, double LargestShear,
    double MomentValue, double MomentX, double DeflectionValue, double DeflectionX, double Stress, double? SpanRatio);

/// <summary>The whole check of one beam in single precision. SpanRatio is null when the deflection is 0.</summary>
public readonly record struct BeamCheckResultF32(
    float ForceA, float ForceB, float MomentA, float MomentB, float LargestShear,
    float MomentValue, float MomentX, float DeflectionValue, float DeflectionX, float Stress, float? SpanRatio);

[StructLayout(LayoutKind.Sequential)]
internal struct NBeamCheck
{
    public double ForceA, ForceB, MomentA, MomentB, LargestShear, MomentValue, MomentX, DeflectionValue, DeflectionX, Stress, SpanRatio;
    public int HasSpanRatio;
}

[StructLayout(LayoutKind.Sequential)]
internal struct NBeamCheckF32
{
    public float ForceA, ForceB, MomentA, MomentB, LargestShear, MomentValue, MomentX, DeflectionValue, DeflectionX, Stress, SpanRatio;
    public int HasSpanRatio;
}

internal static unsafe partial class Native
{
    [LibraryImport(Library, EntryPoint = "rm_beams_beam_check")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_beam_check(double length, int caseKind, double a, double load, double e, double i, double extremeFibre, NBeamCheck* output, NDetail* detail);

    [LibraryImport(Library, EntryPoint = "rm_beams_beam_check_f32")]
    [UnmanagedCallConv(CallConvs = [typeof(CallConvCdecl)])]
    internal static partial int rm_beams_beam_check_f32(float length, int caseKind, float a, float load, float e, float i, float extremeFibre, NBeamCheckF32* output, NDetail* detail);
}

public static unsafe partial class BeamMath
{
    /// <summary>Reactions, largest shear, extreme moment and deflection, stress and span ratio of one beam in one call. For measured inputs use the measured beam types.</summary>
    public static BeamCheckResult BeamCheck(double length, BeamCase kind, double a, double load, double e, double i, double extremeFibre)
    {
        NBeamCheck r = default;
        NDetail d = default;
        Check(Native.rm_beams_beam_check(length, (int)kind, a, load, e, i, extremeFibre, &r, &d), d);
        return new BeamCheckResult(r.ForceA, r.ForceB, r.MomentA, r.MomentB, r.LargestShear, r.MomentValue, r.MomentX,
            r.DeflectionValue, r.DeflectionX, r.Stress, r.HasSpanRatio != 0 ? r.SpanRatio : null);
    }

    /// <summary>Reactions, largest shear, extreme moment and deflection, stress and span ratio of one beam in one call.</summary>
    public static BeamCheckResultF32 BeamCheck(float length, BeamCase kind, float a, float load, float e, float i, float extremeFibre)
    {
        NBeamCheckF32 r = default;
        NDetail d = default;
        Check(Native.rm_beams_beam_check_f32(length, (int)kind, a, load, e, i, extremeFibre, &r, &d), d);
        return new BeamCheckResultF32(r.ForceA, r.ForceB, r.MomentA, r.MomentB, r.LargestShear, r.MomentValue, r.MomentX,
            r.DeflectionValue, r.DeflectionX, r.Stress, r.HasSpanRatio != 0 ? r.SpanRatio : null);
    }
}
