// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
namespace RiceMath.Beams;

/// <summary>A measured number in single precision: a value and its standard deviation.</summary>
public readonly record struct MeasuredF32(float Value, float StdDev)
{
    /// <summary>An exact input (standard deviation 0).</summary>
    public static MeasuredF32 Exact(float value) => new(value, 0.0f);

    /// <summary>Throws the exception of the library when the standard deviation is negative, infinite or NaN.</summary>
    public void Check() => new Measured(Value, StdDev).Check();
}

/// <summary>An output with an uncertainty, in single precision.</summary>
public sealed record UncertainF32
{
    private readonly Uncertain inner;

    internal UncertainF32(Uncertain inner) => this.inner = inner;

    /// <summary>Gets a value that tells if the output is available.</summary>
    public bool IsAvailable => inner.IsAvailable;

    /// <summary>Gets the reason when the output is not available.</summary>
    public string Reason => inner.Reason;

    /// <summary>Gets the value. It throws the exception of the library when the output is not available.</summary>
    public float Value => (float)inner.Value;

    /// <summary>Gets the standard deviation. It throws the exception of the library when the output is not available.</summary>
    public float StdDev => (float)inner.StdDev;

    /// <summary>Gets the partial derivatives of the output for each input, in the order of the plain function.</summary>
    public float[] Gradient => Array.ConvertAll(inner.Gradient, g => (float)g);

    /// <summary>Gets the warnings. A warning names the input.</summary>
    public IReadOnlyList<string> Warnings => inner.Warnings;

    /// <inheritdoc/>
    public override string ToString() => inner.ToString();
}

/// <summary>Reactions with an uncertainty, in single precision.</summary>
public readonly record struct UncertainReactionsF32(UncertainF32 ForceA, UncertainF32 ForceB, UncertainF32 MomentA, UncertainF32 MomentB);

/// <summary>Shear, moment, slope and deflection with an uncertainty, in single precision.</summary>
public readonly record struct UncertainResponseF32(UncertainF32 Shear, UncertainF32 Moment, UncertainF32 Slope, UncertainF32 Deflection);

/// <summary>The extremes with an uncertainty, in single precision.</summary>
public readonly record struct UncertainExtremesF32(UncertainF32 MomentValue, UncertainF32 MomentX, UncertainF32 DeflectionValue, UncertainF32 DeflectionX);

/// <summary>A beam with measured numbers, in single precision. Unused arguments stay at their default (exact 0).</summary>
public readonly record struct MeasuredBeamF32(BeamKind Kind, MeasuredF32 Arg0, MeasuredF32 Arg1, MeasuredF32 Arg2 = default, MeasuredF32 Arg3 = default);
