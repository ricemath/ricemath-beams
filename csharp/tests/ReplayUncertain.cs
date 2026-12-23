// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Globalization;
using RiceMath.Beams;

namespace RiceMath.Beams.Tests;

/// <summary>Replays tests/data/uncertain_reference.tsv through the overloads that take measured numbers.</summary>
internal static partial class Replay
{
    private static double[] Numbers(string text) =>
        text == "none" ? [] : text.Split(',').Select(x => double.Parse(x, CultureInfo.InvariantCulture)).ToArray();

    private static bool Close(double actual, double expected, double floor) =>
        Math.Abs(actual - expected) <= (1e-9 * Math.Abs(expected)) + floor;

    internal static int RunUncertain(string path)
    {
        int count = 0;
        foreach (string line in File.ReadLines(path))
        {
            if (line.Length == 0 || line[0] == '#')
            {
                continue;
            }

            string[] c = line.Split('\t');
            double[] v = Numbers(c[1]);
            double[] s = Numbers(c[2]);
            double[] corr = Numbers(c[3]);
            double[] grad = Numbers(c[4]);
            double std = double.Parse(c[5], CultureInfo.InvariantCulture);
            string[] part = c[0].Split(':');
            Uncertain actual;
            double plain;
            if (part.Length == 1)
            {
                (actual, plain) = Influence(part[0], v, s, corr);
            }
            else
            {
                (actual, plain) = BeamRow(part, v, s, corr);
            }

            double floor = (64 * 2.220446049250313e-16 * grad.Max(Math.Abs)) + 1e-45;
            if (BitConverter.DoubleToInt64Bits(actual.Value) != BitConverter.DoubleToInt64Bits(plain))
            {
                throw new InvalidOperationException(c[0] + ": value differs from the plain call");
            }

            if (!Close(actual.StdDev, std, floor))
            {
                throw new InvalidOperationException(c[0] + ": std_dev " + actual.StdDev + " != " + std);
            }

            if (actual.Gradient.Length != grad.Length)
            {
                throw new InvalidOperationException(c[0] + ": gradient length");
            }

            for (int k = 0; k < grad.Length; k++)
            {
                if (!Close(actual.Gradient[k], grad[k], floor))
                {
                    throw new InvalidOperationException(c[0] + ": gradient " + k + " " + actual.Gradient[k] + " != " + grad[k]);
                }
            }

            count++;
        }

        if (count < 300)
        {
            throw new InvalidOperationException("incomplete uncertain replay: " + count);
        }

        return count;
    }

    private static (Uncertain, double) Influence(string name, double[] v, double[] s, double[] corr)
    {
        Measured M(int k) => new(v[k], s[k]);
        bool linked = corr.Length > 0;
        switch (name)
        {
            case "influence_reaction_a":
                return (linked ? BeamMath.InfluenceReactionAPropagate(v, s, corr) : BeamMath.InfluenceReactionA(M(0), M(1)), BeamMath.InfluenceReactionA(v[0], v[1]));
            case "influence_reaction_b":
                return (linked ? BeamMath.InfluenceReactionBPropagate(v, s, corr) : BeamMath.InfluenceReactionB(M(0), M(1)), BeamMath.InfluenceReactionB(v[0], v[1]));
            case "influence_shear":
                return (linked ? BeamMath.InfluenceShearPropagate(v, s, corr) : BeamMath.InfluenceShear(M(0), M(1), M(2)), BeamMath.InfluenceShear(v[0], v[1], v[2]));
            case "influence_moment":
                return (linked ? BeamMath.InfluenceMomentPropagate(v, s, corr) : BeamMath.InfluenceMoment(M(0), M(1), M(2)), BeamMath.InfluenceMoment(v[0], v[1], v[2]));
            case "influence_deflection":
                return (linked ? BeamMath.InfluenceDeflectionPropagate(v, s, corr) : BeamMath.InfluenceDeflection(M(0), M(1), M(2), M(3), M(4)), BeamMath.InfluenceDeflection(v[0], v[1], v[2], v[3], v[4]));
            case "influence_slope":
                return (linked ? BeamMath.InfluenceSlopePropagate(v, s, corr) : BeamMath.InfluenceSlope(M(0), M(1), M(2), M(3), M(4)), BeamMath.InfluenceSlope(v[0], v[1], v[2], v[3], v[4]));
            default:
                throw new InvalidOperationException(name);
        }
    }

    private static (Uncertain, double) BeamRow(string[] part, double[] v, double[] s, double[] corr)
    {
        var kind = (BeamKind)BeamKinds[part[0]];
        int extra = part[1] switch { "at" => 3, "extremes" => 2, _ => 0 };
        int n = v.Length - extra;
        var p = new double[4];
        Array.Copy(v, p, n);
        var beam = new Beam(kind, p[0], p[1], p[2], p[3]);
        Measured M(int k) => new(v[k], s[k]);
        var mbeam = new MeasuredBeam(kind, M(0), M(1), n > 2 ? M(2) : default, n > 3 ? M(3) : default);
        bool linked = corr.Length > 0;
        string output = part[2];
        switch (part[1])
        {
            case "reactions":
                {
                    var r = linked ? BeamMath.ReactionsPropagate(kind, v, s, corr) : BeamMath.Reactions(mbeam);
                    var plain = BeamMath.Reactions(beam);
                    return output switch
                    {
                        "force_a" => (r.ForceA, plain.ForceA),
                        "force_b" => (r.ForceB, plain.ForceB),
                        "moment_a" => (r.MomentA, plain.MomentA),
                        _ => (r.MomentB, plain.MomentB),
                    };
                }

            case "at":
                {
                    var r = linked ? BeamMath.AtPropagate(kind, v, s, corr) : BeamMath.At(mbeam, M(n), M(n + 1), M(n + 2));
                    var plain = BeamMath.At(beam, v[n], v[n + 1], v[n + 2]);
                    return output switch
                    {
                        "shear" => (r.Shear, plain.Shear),
                        "moment" => (r.Moment, plain.Moment),
                        "slope" => (r.Slope, plain.Slope),
                        _ => (r.Deflection, plain.Deflection),
                    };
                }

            default:
                {
                    var r = linked ? BeamMath.ExtremesPropagate(kind, v, s, corr) : BeamMath.Extremes(mbeam, M(n), M(n + 1));
                    var plain = BeamMath.Extremes(beam, v[n], v[n + 1]);
                    return output switch
                    {
                        "moment" => (r.MomentValue, plain.MomentValue),
                        "moment_x" => (r.MomentX, plain.MomentX),
                        "deflection" => (r.DeflectionValue, plain.DeflectionValue),
                        _ => (r.DeflectionX, plain.DeflectionX),
                    };
                }
        }
    }
}
