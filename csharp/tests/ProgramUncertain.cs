// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using RiceMath.Beams;

namespace RiceMath.Beams.Tests;

internal static partial class Program
{
    /// <summary>The text that csharp/README.md shows for the uncertain example.</summary>
    internal static string[] ReadmeExample()
    {
        var beam = new MeasuredBeam(BeamKind.SimpleUniform, new Measured(6.0, 0.02), new Measured(3.0, 0.1));
        var reactions = BeamMath.Reactions(beam);
        var near = BeamMath.Reactions(new MeasuredBeam(BeamKind.SimplePoint, new Measured(4.0, 0.05), new Measured(3.95, 0.05), new Measured(8.0, 0.1)));
        return [reactions.ForceA.ToString(), near.ForceA.ToString()];
    }

    // Given plain calls with double and float arguments, then they compile without a cast and give the same bits as before.
    private static void PlainCallsStay()
    {
        var beam = new Beam(BeamKind.SimpleUniform, 6.0, 3.0, 0.0, 0.0);
        var beamF = new BeamF32(BeamKind.SimpleUniform, 6.0f, 3.0f, 0.0f, 0.0f);
        double a = BeamMath.At(beam, 1.5, 200.0, 2.0).Moment;
        float b = BeamMath.At(beamF, 1.5f, 200.0f, 2.0f).Moment;
        double c = BeamMath.InfluenceShear(4.0, 1.0, 2.0);
        float d = BeamMath.InfluenceShear(4.0f, 1.0f, 2.0f);
        var u = BeamMath.At(new MeasuredBeam(BeamKind.SimpleUniform, Measured.Exact(6.0), Measured.Exact(3.0)), Measured.Exact(1.5), Measured.Exact(200.0), Measured.Exact(2.0));
        Require(BitConverter.DoubleToInt64Bits(a) == BitConverter.DoubleToInt64Bits(u.Moment.Value), "plain bits");
        Require(u.Moment.StdDev == 0.0 && u.Moment.Warnings.Count == 0, "exact inputs give std_dev 0");
        Require(b > 0.0f && d != 0.0f && c != 0.0, "plain calls run");
        var uf = BeamMath.InfluenceShear(new MeasuredF32(4.0f, 0.0f), MeasuredF32.Exact(1.0f), MeasuredF32.Exact(2.0f));
        Require(BitConverter.SingleToInt32Bits(d) == BitConverter.SingleToInt32Bits(uf.Value), "float uncertain value has the plain bits");
        Require(uf.StdDev == 0.0f && uf.Gradient.Length == 3, "float exact inputs give std_dev 0");
        var uf2 = BeamMath.InfluenceReactionAPropagate([4.0f, 2.0f], [0.001f, 0.002f]);
        Require(uf2.IsAvailable && uf2.StdDev > 0.0f, "float Propagate runs");
        Console.WriteLine("C# plain calls: double and float compile and agree");
    }

    // Given bad std_dev, bad kinds and a warning, then the exceptions and warnings name the input.
    private static void UncertainEdges()
    {
        var bad = Assert<BeamsException>(() => BeamMath.InfluenceReactionA(new Measured(4.0, -1.0), Measured.Exact(1.0)));
        Require(bad.Field == "std_dev", "negative std_dev names std_dev");
        Require(Assert<BeamsException>(() => BeamMath.InfluenceReactionA(new Measured(4.0, double.NaN), Measured.Exact(1.0))).Field == "std_dev", "NaN std_dev");
        Require(Assert<BeamsException>(() => BeamMath.InfluenceReactionA(new Measured(4.0, double.PositiveInfinity), Measured.Exact(1.0))).Field == "std_dev", "infinite std_dev");
        Require(Assert<BeamsException>(() => BeamMath.ReactionsPropagate(BeamKind.SimplePoint, [4.0, 1.0], [0.0, 0.0])).Kind == ErrorKind.LengthMismatch, "length");
        Require(Assert<BeamsException>(() => BeamMath.InfluenceReactionA(new Measured(4.0, 0.1), new Measured(-1.0, 0.0))).Kind == ErrorKind.InvalidInput, "nominal outside range");
        Require(Assert<BeamsException>(() => BeamMath.Extremes(new MeasuredBeam(BeamKind.SimpleEndMoments, Measured.Exact(4.0), Measured.Exact(1.0), Measured.Exact(1.0)), Measured.Exact(1.0), Measured.Exact(1.0))).Kind == ErrorKind.InvalidInput, "no extremes for kind 5");
        var near = BeamMath.InfluenceReactionA(new Measured(4.0, 0.1), new Measured(3.95, 0.05));
        Require(near.IsAvailable && near.Warnings.Count == 1 && near.Warnings[0].Contains("load_x", StringComparison.Ordinal), "near_limit names the input");
        Require(near.ToString().Contains("near_limit", StringComparison.Ordinal), "ToString shows the warning");
        var linked = BeamMath.InfluenceReactionAPropagate([4.0, 2.0], [0.001, 0.002], [1.0, 0.25, 0.25, 1.0]);
        var free = BeamMath.InfluenceReactionAPropagate([4.0, 2.0], [0.001, 0.002]);
        Require(linked.StdDev != free.StdDev && linked.Value == free.Value, "correlation changes only std_dev");
        Console.WriteLine("C# uncertain edges: errors and warnings agree");
    }

    private static void Uncertain(string tsv, string readme)
    {
        PlainCallsStay();
        UncertainEdges();
        int rows = Replay.RunUncertain(tsv);
        string page = File.ReadAllText(readme);
        foreach (string line in ReadmeExample())
        {
            Require(page.Contains(line, StringComparison.Ordinal), "README lacks the example output: " + line);
        }

        Console.WriteLine("C# uncertain replay: " + rows + " rows agree");
    }
}
