// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
namespace RiceMath.Beams;

/// <summary>The single-precision overloads with measured numbers and the lower-level Propagate methods.</summary>
public static unsafe partial class BeamMath
{
    private delegate int BeamPropagateF32(uint kind, float* value, float* std, float* corr, float* ov, float* os, int* on, float* og, NDetail* d);

    private delegate int InfluencePropagateF32(float* value, float* std, float* corr, float* ov, float* os, int* on, float* og, NDetail* d);

    private static void CheckInputsF32(ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr, int n)
    {
        if (value.Length != n || stdDev.Length != n)
        {
            throw BeamsException.Local(ErrorKind.LengthMismatch, value.Length != n ? "value" : "std_dev", "expected " + n + " numbers");
        }

        if (!corr.IsEmpty && corr.Length != n * n)
        {
            throw BeamsException.Local(ErrorKind.InvalidInput, "corr", "expected " + (n * n) + " numbers");
        }

        foreach (float s in stdDev)
        {
            new MeasuredF32(0.0f, s).Check();
        }
    }

    private static UncertainF32 WrapF32(float v, float s, int note, ReadOnlySpan<float> grad, string[] names)
    {
        var g = new double[grad.Length];
        for (int k = 0; k < g.Length; k++)
        {
            g[k] = grad[k];
        }

        return new UncertainF32(new Uncertain(v, s, note, g, names));
    }

    private static UncertainF32[] RunBeamF32(BeamPropagateF32 call, BeamKind kind, ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr, string[] names)
    {
        int n = names.Length;
        CheckInputsF32(value, stdDev, corr, n);
        var ov = new float[4];
        var os = new float[4];
        var on = new int[4];
        var og = new float[4 * n];
        NDetail d = default;
        int status;
        fixed (float* pv = value, ps = stdDev, pc = corr, pov = ov, pos = os, pog = og)
        fixed (int* pon = on)
        {
            status = call((uint)kind, pv, ps, corr.IsEmpty ? null : pc, pov, pos, pon, pog, &d);
        }

        Check(status, d);
        var result = new UncertainF32[4];
        for (int k = 0; k < 4; k++)
        {
            result[k] = WrapF32(ov[k], os[k], on[k], og.AsSpan(k * n, n), names);
        }

        return result;
    }

    private static UncertainF32 RunInfluenceF32(InfluencePropagateF32 call, string[] names, ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr)
    {
        int n = names.Length;
        CheckInputsF32(value, stdDev, corr, n);
        float ov = 0;
        float os = 0;
        int on = 0;
        var og = new float[n];
        NDetail d = default;
        int status;
        fixed (float* pv = value, ps = stdDev, pc = corr, pog = og)
        {
            status = call(pv, ps, corr.IsEmpty ? null : pc, &ov, &os, &on, pog, &d);
        }

        Check(status, d);
        return WrapF32(ov, os, on, og, names);
    }

    private static UncertainF32 RunInfluenceF32(InfluencePropagateF32 call, string[] names, params MeasuredF32[] inputs)
    {
        var v = new float[inputs.Length];
        var s = new float[inputs.Length];
        for (int k = 0; k < inputs.Length; k++)
        {
            inputs[k].Check();
            v[k] = inputs[k].Value;
            s[k] = inputs[k].StdDev;
        }

        return RunInfluenceF32(call, names, v, s, default);
    }

    private static float[] InputsF32(MeasuredBeamF32 beam, ReadOnlySpan<MeasuredF32> extra, out float[] std)
    {
        int n = KindNames(beam.Kind).Length;
        MeasuredF32[] all = [beam.Arg0, beam.Arg1, beam.Arg2, beam.Arg3];
        var m = new MeasuredF32[n + extra.Length];
        all.AsSpan(0, n).CopyTo(m);
        extra.CopyTo(m.AsSpan(n));
        var value = new float[m.Length];
        std = new float[m.Length];
        for (int k = 0; k < m.Length; k++)
        {
            m[k].Check();
            value[k] = m[k].Value;
            std[k] = m[k].StdDev;
        }

        return value;
    }

    /// <summary>The lower-level form of the reactions with an uncertainty, in single precision.</summary>
    public static UncertainReactionsF32 ReactionsPropagate(BeamKind kind, ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default)
    {
        var r = RunBeamF32(Native.rm_beams_reactions_f32_propagate, kind, value, stdDev, corr, KindNames(kind));
        return new UncertainReactionsF32(r[0], r[1], r[2], r[3]);
    }

    /// <summary>The lower-level form of the response with an uncertainty, in single precision.</summary>
    public static UncertainResponseF32 AtPropagate(BeamKind kind, ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default)
    {
        var r = RunBeamF32(Native.rm_beams_at_f32_propagate, kind, value, stdDev, corr, Names(kind, AtNames));
        return new UncertainResponseF32(r[0], r[1], r[2], r[3]);
    }

    /// <summary>The lower-level form of the extremes with an uncertainty, in single precision.</summary>
    public static UncertainExtremesF32 ExtremesPropagate(BeamKind kind, ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default)
    {
        if ((uint)kind == 5)
        {
            throw BeamsException.Local(ErrorKind.InvalidInput, "kind", "has no uncertain extremes");
        }

        var r = RunBeamF32(Native.rm_beams_extremes_f32_propagate, kind, value, stdDev, corr, Names(kind, ExtremesNames));
        return new UncertainExtremesF32(r[0], r[1], r[2], r[3]);
    }

    /// <summary>The support forces and moments of a beam, with an uncertainty.</summary>
    public static UncertainReactionsF32 Reactions(MeasuredBeamF32 beam)
    {
        float[] v = InputsF32(beam, [], out float[] s);
        return ReactionsPropagate(beam.Kind, v, s);
    }

    /// <summary>Shear, moment, slope and deflection at x, with an uncertainty.</summary>
    public static UncertainResponseF32 At(MeasuredBeamF32 beam, MeasuredF32 x, MeasuredF32 e, MeasuredF32 i)
    {
        float[] v = InputsF32(beam, [x, e, i], out float[] s);
        return AtPropagate(beam.Kind, v, s);
    }

    /// <summary>The extreme moment and deflection of a beam, with an uncertainty.</summary>
    public static UncertainExtremesF32 Extremes(MeasuredBeamF32 beam, MeasuredF32 e, MeasuredF32 i)
    {
        float[] v = InputsF32(beam, [e, i], out float[] s);
        return ExtremesPropagate(beam.Kind, v, s);
    }

    /// <summary>The lower-level form of the influence line for reaction A: inputs span, load_x.</summary>
    public static UncertainF32 InfluenceReactionAPropagate(ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default) =>
        RunInfluenceF32(Native.rm_beams_influence_reaction_a_f32_propagate, Two, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for reaction B: inputs span, load_x.</summary>
    public static UncertainF32 InfluenceReactionBPropagate(ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default) =>
        RunInfluenceF32(Native.rm_beams_influence_reaction_b_f32_propagate, Two, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for shear: inputs span, section, load_x.</summary>
    public static UncertainF32 InfluenceShearPropagate(ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default) =>
        RunInfluenceF32(Native.rm_beams_influence_shear_f32_propagate, Three, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for moment: inputs span, section, load_x.</summary>
    public static UncertainF32 InfluenceMomentPropagate(ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default) =>
        RunInfluenceF32(Native.rm_beams_influence_moment_f32_propagate, Three, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for deflection: inputs span, section, load_x, e, i.</summary>
    public static UncertainF32 InfluenceDeflectionPropagate(ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default) =>
        RunInfluenceF32(Native.rm_beams_influence_deflection_f32_propagate, Five, value, stdDev, corr);

    /// <summary>The lower-level form of the influence line for slope: inputs span, section, load_x, e, i.</summary>
    public static UncertainF32 InfluenceSlopePropagate(ReadOnlySpan<float> value, ReadOnlySpan<float> stdDev, ReadOnlySpan<float> corr = default) =>
        RunInfluenceF32(Native.rm_beams_influence_slope_f32_propagate, Five, value, stdDev, corr);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static UncertainF32 InfluenceReactionA(MeasuredF32 span, MeasuredF32 loadX) => RunInfluenceF32(Native.rm_beams_influence_reaction_a_f32_propagate, Two, span, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static UncertainF32 InfluenceReactionB(MeasuredF32 span, MeasuredF32 loadX) => RunInfluenceF32(Native.rm_beams_influence_reaction_b_f32_propagate, Two, span, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static UncertainF32 InfluenceShear(MeasuredF32 span, MeasuredF32 section, MeasuredF32 loadX) => RunInfluenceF32(Native.rm_beams_influence_shear_f32_propagate, Three, span, section, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static UncertainF32 InfluenceMoment(MeasuredF32 span, MeasuredF32 section, MeasuredF32 loadX) => RunInfluenceF32(Native.rm_beams_influence_moment_f32_propagate, Three, span, section, loadX);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static UncertainF32 InfluenceDeflection(MeasuredF32 span, MeasuredF32 section, MeasuredF32 loadX, MeasuredF32 e, MeasuredF32 i) =>
        RunInfluenceF32(Native.rm_beams_influence_deflection_f32_propagate, Five, span, section, loadX, e, i);

    /// <summary>An influence-line value, with an uncertainty.</summary>
    public static UncertainF32 InfluenceSlope(MeasuredF32 span, MeasuredF32 section, MeasuredF32 loadX, MeasuredF32 e, MeasuredF32 i) =>
        RunInfluenceF32(Native.rm_beams_influence_slope_f32_propagate, Five, span, section, loadX, e, i);
}
