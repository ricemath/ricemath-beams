// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Globalization;

namespace RiceMath.Beams;

/// <summary>A measured number: a value and its standard deviation (the unit of the value; for a temperature, a difference).</summary>
public readonly record struct Measured(double Value, double StdDev)
{
    /// <summary>An exact input (standard deviation 0).</summary>
    public static Measured Exact(double value) => new(value, 0.0);

    /// <summary>Throws the exception of the library when the standard deviation is negative, infinite or NaN.</summary>
    public void Check()
    {
        if (!double.IsFinite(StdDev) || StdDev < 0.0)
        {
            throw BeamsException.Local(ErrorKind.InvalidInput, "std_dev", "std_dev must be finite and not negative");
        }
    }
}

/// <summary>An output with an uncertainty. It holds the gradient (partial derivatives in the order of the inputs) and the warnings.</summary>
public sealed record Uncertain
{
    private readonly double value;
    private readonly double stdDev;

    internal Uncertain(double value, double stdDev, int note, double[] gradient, string[] names)
    {
        this.value = value;
        this.stdDev = stdDev;
        Gradient = gradient;
        int kind = note & 255;
        int position = (note >> 8) - 1;
        string input = position >= 0 && position < names.Length ? names[position] : string.Empty;
        if (kind == 2)
        {
            IsAvailable = false;
            Reason = "unavailable: the output has a jump within 2 standard deviations of " + (input.Length > 0 ? input : "an input");
            Warnings = [];
        }
        else
        {
            IsAvailable = true;
            Reason = string.Empty;
            Warnings = kind == 1 ? ["near_limit: " + input] : [];
        }
    }

    /// <summary>Gets a value that tells if the output is available. A jump near the nominal point makes it unavailable.</summary>
    public bool IsAvailable { get; }

    /// <summary>Gets the reason when the output is not available.</summary>
    public string Reason { get; }

    /// <summary>Gets the value. It throws the exception of the library when the output is not available.</summary>
    public double Value => IsAvailable ? value : throw BeamsException.Local(ErrorKind.Unavailable, string.Empty, Reason);

    /// <summary>Gets the standard deviation. It throws the exception of the library when the output is not available.</summary>
    public double StdDev => IsAvailable ? stdDev : throw BeamsException.Local(ErrorKind.Unavailable, string.Empty, Reason);

    /// <summary>Gets the partial derivatives of the output for each input, in the order of the plain function.</summary>
    public double[] Gradient { get; }

    /// <summary>Gets the warnings. A warning names the input.</summary>
    public IReadOnlyList<string> Warnings { get; }

    /// <inheritdoc/>
    public override string ToString()
    {
        string text = IsAvailable
            ? value.ToString("R", CultureInfo.InvariantCulture) + " +/- " + stdDev.ToString("R", CultureInfo.InvariantCulture)
            : Reason;
        return Warnings.Count == 0 ? text : text + " (" + string.Join("; ", Warnings) + ")";
    }
}

/// <summary>Reactions with an uncertainty.</summary>
public readonly record struct UncertainReactions(Uncertain ForceA, Uncertain ForceB, Uncertain MomentA, Uncertain MomentB);

/// <summary>Shear, moment, slope and deflection with an uncertainty.</summary>
public readonly record struct UncertainResponse(Uncertain Shear, Uncertain Moment, Uncertain Slope, Uncertain Deflection);

/// <summary>The extremes with an uncertainty.</summary>
public readonly record struct UncertainExtremes(Uncertain MomentValue, Uncertain MomentX, Uncertain DeflectionValue, Uncertain DeflectionX);

/// <summary>A beam with measured numbers. Unused arguments stay at their default (exact 0).</summary>
public readonly record struct MeasuredBeam(BeamKind Kind, Measured Arg0, Measured Arg1, Measured Arg2 = default, Measured Arg3 = default);
