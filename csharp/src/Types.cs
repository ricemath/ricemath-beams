// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Runtime.InteropServices;

namespace RiceMath.Beams;

/// <summary>The kind of a beam. The numbers Arg0 to Arg3 of a beam follow the constructor of that kind.</summary>
public enum BeamKind : uint
{
    SimplePoint = 0,
    SimpleUniform = 1,
    SimplePartialUniform = 2,
    SimpleTriangular = 3,
    SimpleCouple = 4,
    SimpleEndMoments = 5,
    CantileverPoint = 6,
    CantileverUniform = 7,
    CantileverEndCouple = 8,
    CantileverPartialUniform = 9,
    CantileverTriangular = 10,
    FixedPoint = 11,
    FixedUniform = 12,
    ProppedPoint = 13,
    ProppedUniform = 14,
    OverhangPoint = 15,
    OverhangUniform = 16,
}

/// <summary>The kind of a load. Point: a and p. Couple: a and m. Distributed: a1, a2, w1 and w2.</summary>
public enum LoadKind : uint
{
    Point = 0,
    Couple = 1,
    Distributed = 2,
}

/// <summary>The supports of a beam with loads.</summary>
public enum SupportCode : uint
{
    SimpleSimple = 0,
    FixedFree = 1,
    FixedFixed = 2,
    FixedSimple = 3,
}

/// <summary>The support at a node of the stiffness method.</summary>
public enum NodeSupport : uint
{
    Free = 0,
    Pinned = 1,
    Fixed = 2,
}

/// <summary>The kind of an error of the library.</summary>
public enum ErrorKind
{
    InvalidInput = 1,
    LengthMismatch = 2,
    NoValue = 3,
    NullPointer = 4,
    Panic = 5,
    UnknownError = 6,
    Unavailable = 7,
    NonFinite = 8,
}

/// <summary>A beam of one kind with up to four numbers.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Beam(BeamKind Kind, double Arg0, double Arg1, double Arg2, double Arg3);

/// <summary>One load of a beam.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct Load(LoadKind Kind, double Arg0, double Arg1, double Arg2, double Arg3);

/// <summary>The forces and moments at the supports.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BeamReactions(double ForceA, double ForceB, double MomentA, double MomentB);

/// <summary>Shear, moment, slope and deflection at one point.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BeamResponse(double Shear, double Moment, double Slope, double Deflection);

/// <summary>The extreme moment and deflection with their places.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BeamExtremes(double MomentValue, double MomentX, double DeflectionValue, double DeflectionX);

/// <summary>The largest moment of a moving load.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct MovingMoment(double Value, double Section, double Front);

/// <summary>The load of one span of a continuous beam.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SpanLoad(double Length, double W, double P, double A);

/// <summary>The moments and shears at the ends of one span.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SpanEnds(double MomentLeft, double MomentRight, double ShearLeft, double ShearRight);

/// <summary>The solution of the stiffness method.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SpanSolution(double ForceA, double ForceB, double MomentA, double MomentB, double DeflectionA, double SlopeA, double DeflectionB, double SlopeB);

/// <summary>One span of the stiffness method with its loads.</summary>
public readonly record struct StiffnessSpan(double Length, double E, double I, Load[] Loads);

/// <summary>A beam of one kind with up to four numbers.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BeamF32(BeamKind Kind, float Arg0, float Arg1, float Arg2, float Arg3);

/// <summary>One load of a beam.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct LoadF32(LoadKind Kind, float Arg0, float Arg1, float Arg2, float Arg3);

/// <summary>The forces and moments at the supports.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BeamReactionsF32(float ForceA, float ForceB, float MomentA, float MomentB);

/// <summary>Shear, moment, slope and deflection at one point.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BeamResponseF32(float Shear, float Moment, float Slope, float Deflection);

/// <summary>The extreme moment and deflection with their places.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct BeamExtremesF32(float MomentValue, float MomentX, float DeflectionValue, float DeflectionX);

/// <summary>The largest moment of a moving load.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct MovingMomentF32(float Value, float Section, float Front);

/// <summary>The load of one span of a continuous beam.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SpanLoadF32(float Length, float W, float P, float A);

/// <summary>The moments and shears at the ends of one span.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SpanEndsF32(float MomentLeft, float MomentRight, float ShearLeft, float ShearRight);

/// <summary>The solution of the stiffness method.</summary>
[StructLayout(LayoutKind.Sequential)]
public readonly record struct SpanSolutionF32(float ForceA, float ForceB, float MomentA, float MomentB, float DeflectionA, float SlopeA, float DeflectionB, float SlopeB);

/// <summary>One span of the stiffness method with its loads.</summary>
public readonly record struct StiffnessSpanF32(float Length, float E, float I, LoadF32[] Loads);


/// <summary>The C record of the whole-beam check (double).</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct NBeamCheck
{
    public double ForceA, ForceB, MomentA, MomentB, LargestShear, MomentValue, MomentX, DeflectionValue, DeflectionX, Stress, SpanRatio;
    public int HasSpanRatio;
}

/// <summary>The C record of the whole-beam check (float).</summary>
[StructLayout(LayoutKind.Sequential)]
internal struct NBeamCheckF32
{
    public float ForceA, ForceB, MomentA, MomentB, LargestShear, MomentValue, MomentX, DeflectionValue, DeflectionX, Stress, SpanRatio;
    public int HasSpanRatio;
}

/// <summary>Reactions, largest shear, extreme moment and deflection, stress and span ratio of one beam; SpanRatio is null when the deflection is 0.</summary>
public readonly record struct BeamCheckResult(double ForceA, double ForceB, double MomentA, double MomentB, double LargestShear, double MomentValue, double MomentX, double DeflectionValue, double DeflectionX, double Stress, double? SpanRatio);

/// <summary>The single precision form of <see cref="BeamCheckResult"/>.</summary>
public readonly record struct BeamCheckResultF32(float ForceA, float ForceB, float MomentA, float MomentB, float LargestShear, float MomentValue, float MomentX, float DeflectionValue, float DeflectionX, float Stress, float? SpanRatio);
