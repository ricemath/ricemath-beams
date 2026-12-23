// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using RiceMath.Beams;

namespace RiceMath.Beams.Tests;

internal static partial class Replay
{
    private static object Run(string function, string what, double[] a)
    {
        if (BeamKinds.TryGetValue(function, out int kind))
        {
            int extra = what switch { "at" => 3, "extremes" => 2, _ => 0 };
            int offset = a.Length - extra;
            var p = new double[4];
            for (int k = 0; k < offset; k++)
            {
                p[k] = (double)a[k];
            }

            var beam = new Beam((BeamKind)kind, p[0], p[1], p[2], p[3]);
            return what switch
            {
                "new" => Empty(BeamMath.Reactions(beam)),
                "reactions" => BeamMath.Reactions(beam),
                "at" => BeamMath.At(beam, (double)a[offset], (double)a[offset + 1], (double)a[offset + 2]),
                "extremes" => BeamMath.Extremes(beam, (double)a[offset], (double)a[offset + 1]),
                _ => throw new InvalidOperationException(what),
            };
        }

        if (function.StartsWith("loaded_beam", StringComparison.Ordinal))
        {
            int start = function == "loaded_beam_supports" ? 1 : 0;
            int n = (int)a[start + 1];
            var loads = new Load[n];
            for (int k = 0; k < n; k++)
            {
                int q = start + 2 + (5 * k);
                loads[k] = new Load((LoadKind)(uint)a[q], (double)a[q + 1], (double)a[q + 2], (double)a[q + 3], (double)a[q + 4]);
            }

            var supports = start == 1 ? (SupportCode)(uint)a[0] : SupportCode.SimpleSimple;
            double length = (double)a[start];
            int o = start + 2 + (5 * n);
            return what switch
            {
                "new" => Empty(BeamMath.LoadedReactions(length, supports, loads)),
                "reactions" => BeamMath.LoadedReactions(length, supports, loads),
                "at" => BeamMath.LoadedAt(length, supports, loads, (double)a[o], (double)a[o + 1], (double)a[o + 2]),
                "extremes" => BeamMath.LoadedExtremes(length, supports, loads, (double)a[o], (double)a[o + 1]),
                _ => throw new InvalidOperationException(what),
            };
        }

        if (function.StartsWith("influence_", StringComparison.Ordinal))
        {
            var v = Array.ConvertAll(a, x => (double)x);
            return function switch
            {
                "influence_reaction_a" => BeamMath.InfluenceReactionA(v[0], v[1]),
                "influence_reaction_b" => BeamMath.InfluenceReactionB(v[0], v[1]),
                "influence_shear" => BeamMath.InfluenceShear(v[0], v[1], v[2]),
                "influence_moment" => BeamMath.InfluenceMoment(v[0], v[1], v[2]),
                _ => throw new InvalidOperationException(function),
            };
        }

        if (function.StartsWith("moving_", StringComparison.Ordinal))
        {
            int lead = function.EndsWith("_at", StringComparison.Ordinal) ? 2 : 1;
            int n = (int)a[lead];
            int ns = (int)a[lead + 1];
            var axles = Array.ConvertAll(a[(lead + 2)..(lead + 2 + n)], x => (double)x);
            var spacings = Array.ConvertAll(a[(lead + 2 + n)..(lead + 2 + n + ns)], x => (double)x);
            return lead == 2
                ? BeamMath.MovingMaxMomentAt((double)a[0], (double)a[1], axles, spacings)
                : BeamMath.MovingMaxMoment((double)a[0], axles, spacings);
        }

        if (function.StartsWith("continuous_", StringComparison.Ordinal))
        {
            int n = (int)a[0];
            var spans = new SpanLoad[n];
            for (int k = 0; k < n; k++)
            {
                spans[k] = new SpanLoad((double)a[1 + (4 * k)], (double)a[2 + (4 * k)], (double)a[3 + (4 * k)], (double)a[4 + (4 * k)]);
            }

            if (function == "continuous_span_ends")
            {
                return BeamMath.ContinuousSpanEnds(spans);
            }

            int o = 1 + (4 * n);
            return BeamMath.ContinuousAt(spans, (int)a[o], (double)a[o + 1], (double)a[o + 2], (double)a[o + 3]);
        }

        throw new InvalidOperationException("Unmapped replay: " + function);
    }

    private static object RunF32(string function, string what, double[] a)
    {
        if (BeamKinds.TryGetValue(function, out int kind))
        {
            int extra = what switch { "at" => 3, "extremes" => 2, _ => 0 };
            int offset = a.Length - extra;
            var p = new float[4];
            for (int k = 0; k < offset; k++)
            {
                p[k] = (float)a[k];
            }

            var beam = new BeamF32((BeamKind)kind, p[0], p[1], p[2], p[3]);
            return what switch
            {
                "new" => Empty(BeamMath.Reactions(beam)),
                "reactions" => BeamMath.Reactions(beam),
                "at" => BeamMath.At(beam, (float)a[offset], (float)a[offset + 1], (float)a[offset + 2]),
                "extremes" => BeamMath.Extremes(beam, (float)a[offset], (float)a[offset + 1]),
                _ => throw new InvalidOperationException(what),
            };
        }

        if (function.StartsWith("loaded_beam", StringComparison.Ordinal))
        {
            int start = function == "loaded_beam_supports" ? 1 : 0;
            int n = (int)a[start + 1];
            var loads = new LoadF32[n];
            for (int k = 0; k < n; k++)
            {
                int q = start + 2 + (5 * k);
                loads[k] = new LoadF32((LoadKind)(uint)a[q], (float)a[q + 1], (float)a[q + 2], (float)a[q + 3], (float)a[q + 4]);
            }

            var supports = start == 1 ? (SupportCode)(uint)a[0] : SupportCode.SimpleSimple;
            float length = (float)a[start];
            int o = start + 2 + (5 * n);
            return what switch
            {
                "new" => Empty(BeamMath.LoadedReactions(length, supports, loads)),
                "reactions" => BeamMath.LoadedReactions(length, supports, loads),
                "at" => BeamMath.LoadedAt(length, supports, loads, (float)a[o], (float)a[o + 1], (float)a[o + 2]),
                "extremes" => BeamMath.LoadedExtremes(length, supports, loads, (float)a[o], (float)a[o + 1]),
                _ => throw new InvalidOperationException(what),
            };
        }

        if (function.StartsWith("influence_", StringComparison.Ordinal))
        {
            var v = Array.ConvertAll(a, x => (float)x);
            return function switch
            {
                "influence_reaction_a" => BeamMath.InfluenceReactionA(v[0], v[1]),
                "influence_reaction_b" => BeamMath.InfluenceReactionB(v[0], v[1]),
                "influence_shear" => BeamMath.InfluenceShear(v[0], v[1], v[2]),
                "influence_moment" => BeamMath.InfluenceMoment(v[0], v[1], v[2]),
                _ => throw new InvalidOperationException(function),
            };
        }

        if (function.StartsWith("moving_", StringComparison.Ordinal))
        {
            int lead = function.EndsWith("_at", StringComparison.Ordinal) ? 2 : 1;
            int n = (int)a[lead];
            int ns = (int)a[lead + 1];
            var axles = Array.ConvertAll(a[(lead + 2)..(lead + 2 + n)], x => (float)x);
            var spacings = Array.ConvertAll(a[(lead + 2 + n)..(lead + 2 + n + ns)], x => (float)x);
            return lead == 2
                ? BeamMath.MovingMaxMomentAt((float)a[0], (float)a[1], axles, spacings)
                : BeamMath.MovingMaxMoment((float)a[0], axles, spacings);
        }

        if (function.StartsWith("continuous_", StringComparison.Ordinal))
        {
            int n = (int)a[0];
            var spans = new SpanLoadF32[n];
            for (int k = 0; k < n; k++)
            {
                spans[k] = new SpanLoadF32((float)a[1 + (4 * k)], (float)a[2 + (4 * k)], (float)a[3 + (4 * k)], (float)a[4 + (4 * k)]);
            }

            if (function == "continuous_span_ends")
            {
                return BeamMath.ContinuousSpanEnds(spans);
            }

            int o = 1 + (4 * n);
            return BeamMath.ContinuousAt(spans, (int)a[o], (float)a[o + 1], (float)a[o + 2], (float)a[o + 3]);
        }

        throw new InvalidOperationException("Unmapped replay: " + function);
    }

}
