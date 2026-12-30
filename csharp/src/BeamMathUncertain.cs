// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
namespace RiceMath.Beams;

/// <summary>The overloads with measured numbers and the lower-level Propagate methods.</summary>
public static unsafe partial class BeamMath
{
    private static readonly string[] AtNames = ["x", "e", "i"];
    private static readonly string[] ExtremesNames = ["e", "i"];
    private static readonly string[] Two = ["span", "load_x"];
    private static readonly string[] Three = ["span", "section", "load_x"];
    private static readonly string[] Five = ["span", "section", "load_x", "e", "i"];

    private delegate int BeamPropagate(uint kind, double* value, double* std, double* corr, double* ov, double* os, int* on, double* og, NDetail* d);

    private delegate int InfluencePropagate(double* value, double* std, double* corr, double* ov, double* os, int* on, double* og, NDetail* d);

    private static string[] KindNames(BeamKind kind) => (uint)kind switch
    {
        0 => ["span", "a", "p"],
        1 or 3 or 12 or 14 => ["span", "w"],
        5 => ["span", "ma", "mb"],
        6 => ["length", "a", "p"],
        7 or 10 => ["length", "w"],
        8 => ["length", "m"],
        _ => throw BeamsException.Local(ErrorKind.InvalidInput, "kind", "has no uncertain form"),
    };

    private static string[] Names(BeamKind kind, string[] extra) => [.. KindNames(kind), .. extra];

    private static void Split(ReadOnlySpan<Measured> inputs, double[] value, double[] std)
    {
        for (int k = 0; k < inputs.Length; k++)
        {
            inputs[k].Check();
            value[k] = inputs[k].Value;
            std[k] = inputs[k].StdDev;
        }
    }

    private static void CheckInputs(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, int n)
    {
        if (value.Length != n || stdDev.Length != n)
        {
            throw BeamsException.Local(ErrorKind.LengthMismatch, value.Length != n ? "value" : "std_dev", "expected " + n + " numbers");
        }

        if (!corr.IsEmpty && corr.Length != n * n)
        {
            throw BeamsException.Local(ErrorKind.InvalidInput, "corr", "expected " + (n * n) + " numbers");
        }

        foreach (double s in stdDev)
        {
            new Measured(0.0, s).Check();
        }
    }

    private static double[] Inputs(MeasuredBeam beam, ReadOnlySpan<Measured> extra, out double[] std)
    {
        int n = KindNames(beam.Kind).Length;
        Measured[] all = [beam.Arg0, beam.Arg1, beam.Arg2, beam.Arg3];
        var m = new Measured[n + extra.Length];
        all.AsSpan(0, n).CopyTo(m);
        extra.CopyTo(m.AsSpan(n));
        var value = new double[m.Length];
        std = new double[m.Length];
        Split(m, value, std);
        return value;
    }

    private static Uncertain[] RunBeam(BeamPropagate call, BeamKind kind, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr, string[] names)
    {
        int n = names.Length;
        CheckInputs(value, stdDev, corr, n);
        var ov = new double[4];
        var os = new double[4];
        var on = new int[4];
        var og = new double[4 * n];
        NDetail d = default;
        int status;
        fixed (double* pv = value, ps = stdDev, pc = corr, pov = ov, pos = os, pog = og)
        fixed (int* pon = on)
        {
            status = call((uint)kind, pv, ps, corr.IsEmpty ? null : pc, pov, pos, pon, pog, &d);
        }

        Check(status, d);
        var result = new Uncertain[4];
        for (int k = 0; k < 4; k++)
        {
            result[k] = new Uncertain(ov[k], os[k], on[k], og[(k * n)..((k * n) + n)], names);
        }

        return result;
    }

    private static Uncertain RunInfluence(InfluencePropagate call, string[] names, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr)
    {
        int n = names.Length;
        CheckInputs(value, stdDev, corr, n);
        double ov = 0;
        double os = 0;
        int on = 0;
        var og = new double[n];
        NDetail d = default;
        int status;
        fixed (double* pv = value, ps = stdDev, pc = corr, pog = og)
        {
            status = call(pv, ps, corr.IsEmpty ? null : pc, &ov, &os, &on, pog, &d);
        }

        Check(status, d);
        return new Uncertain(ov, os, on, og, names);
    }

    private static Uncertain RunInfluence(InfluencePropagate call, string[] names, params Measured[] inputs)
    {
        var v = new double[inputs.Length];
        var s = new double[inputs.Length];
        Split(inputs, v, s);
        return RunInfluence(call, names, v, s, default);
    }

    /// <summary>The lower-level form of the reactions with an uncertainty: spans of values and standard deviations, and an optional row-major correlation matrix (empty for the identity).</summary>
    public static UncertainReactions ReactionsPropagate(BeamKind kind, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        var r = RunBeam(Native.rm_beams_reactions_propagate, kind, value, stdDev, corr, KindNames(kind));
        return new UncertainReactions(r[0], r[1], r[2], r[3]);
    }

    /// <summary>The lower-level form of the response with an uncertainty. The inputs are the numbers of the beam, then x, e, i.</summary>
    public static UncertainResponse AtPropagate(BeamKind kind, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        var r = RunBeam(Native.rm_beams_at_propagate, kind, value, stdDev, corr, Names(kind, AtNames));
        return new UncertainResponse(r[0], r[1], r[2], r[3]);
    }

    /// <summary>The lower-level form of the extremes with an uncertainty. The inputs are the numbers of the beam, then e, i.</summary>
    public static UncertainExtremes ExtremesPropagate(BeamKind kind, ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default)
    {
        if ((uint)kind == 5)
        {
            throw BeamsException.Local(ErrorKind.InvalidInput, "kind", "has no uncertain extremes");
        }

        var r = RunBeam(Native.rm_beams_extremes_propagate, kind, value, stdDev, corr, Names(kind, ExtremesNames));
        return new UncertainExtremes(r[0], r[1], r[2], r[3]);
    }

    /// <summary>The support forces and moments of a beam, with an uncertainty.</summary>
    public static UncertainReactions Reactions(MeasuredBeam beam)
    {
        double[] v = Inputs(beam, [], out double[] s);
        return ReactionsPropagate(beam.Kind, v, s);
    }

    /// <summary>Shear, moment, slope and deflection at x, with an uncertainty.</summary>
    public static UncertainResponse At(MeasuredBeam beam, Measured x, Measured e, Measured i)
    {
        double[] v = Inputs(beam, [x, e, i], out double[] s);
        return AtPropagate(beam.Kind, v, s);
    }

    /// <summary>The extreme moment and deflection of a beam, with an uncertainty.</summary>
    public static UncertainExtremes Extremes(MeasuredBeam beam, Measured e, Measured i)
    {
        double[] v = Inputs(beam, [e, i], out double[] s);
        return ExtremesPropagate(beam.Kind, v, s);
    }

    /// <summary>The lower-level form of the influence line for reaction A: inputs span, load_x.</summary>
    public static Uncertain InfluenceReactionAPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        RunInfluence(Native.rm_beams_influence_reaction_a_propagate, Two, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for reaction B: inputs span, load_x.</summary>
    public static Uncertain InfluenceReactionBPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        RunInfluence(Native.rm_beams_influence_reaction_b_propagate, Two, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for shear: inputs span, section, load_x.</summary>
    public static Uncertain InfluenceShearPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        RunInfluence(Native.rm_beams_influence_shear_propagate, Three, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for moment: inputs span, section, load_x.</summary>
    public static Uncertain InfluenceMomentPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        RunInfluence(Native.rm_beams_influence_moment_propagate, Three, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for deflection: inputs span, section, load_x, e, i.</summary>
    public static Uncertain InfluenceDeflectionPropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        RunInfluence(Native.rm_beams_influence_deflection_propagate, Five, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for slope: inputs span, section, load_x, e, i.</summary>
    public static Uncertain InfluenceSlopePropagate(ReadOnlySpan<double> value, ReadOnlySpan<double> stdDev, ReadOnlySpan<double> corr = default) =>
        RunInfluence(Native.rm_beams_influence_slope_propagate, Five, value, stdDev, corr);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static Uncertain InfluenceReactionA(Measured span, Measured loadX) => RunInfluence(Native.rm_beams_influence_reaction_a_propagate, Two, span, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static Uncertain InfluenceReactionB(Measured span, Measured loadX) => RunInfluence(Native.rm_beams_influence_reaction_b_propagate, Two, span, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static Uncertain InfluenceShear(Measured span, Measured section, Measured loadX) => RunInfluence(Native.rm_beams_influence_shear_propagate, Three, span, section, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static Uncertain InfluenceMoment(Measured span, Measured section, Measured loadX) => RunInfluence(Native.rm_beams_influence_moment_propagate, Three, span, section, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static Uncertain InfluenceDeflection(Measured span, Measured section, Measured loadX, Measured e, Measured i) =>
        RunInfluence(Native.rm_beams_influence_deflection_propagate, Five, span, section, loadX, e, i);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static Uncertain InfluenceSlope(Measured span, Measured section, Measured loadX, Measured e, Measured i) =>
        RunInfluence(Native.rm_beams_influence_slope_propagate, Five, span, section, loadX, e, i);
}
