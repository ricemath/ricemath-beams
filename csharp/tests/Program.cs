// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Diagnostics;
using System.Reflection;
using System.Text.RegularExpressions;
using RiceMath.Beams;

namespace RiceMath.Beams.Tests;

/// <summary>The tests. The program returns 0 when all pass and 1 on the first failure.</summary>
internal static partial class Program
{
    private static int Main(string[] args)
    {
        try
        {
            if (args.Length == 1 && args[0] == "--load-fail")
            {
                return LoadFailChild();
            }

            if (args.Length != 4)
            {
                Console.Error.WriteLine("usage: tests <fixture_results.tsv> <ricemath_beams.h> <csharp/README.md> <uncertain_reference.tsv>");
                return 2;
            }

            Coverage(args[1], args[2]);
            Uncertain(args[3], args[2]);
            Replay.RunFile(args[0], 1);
            Replay.RunFile(args[0], 4);
            Errors();
            Stiffness();
            WholeCheck();
            Threads();
            LoaderMessage();
            Console.WriteLine("C# tests: all passed");
            return 0;
        }
        catch (Exception ex)
        {
            Console.Error.WriteLine("C# tests: FAILED: " + ex);
            return 1;
        }
    }

    private static void Require(bool condition, string message)
    {
        if (!condition)
        {
            throw new InvalidOperationException(message);
        }
    }

    private static string Pascal(string name)
    {
        string core = name.Replace("rm_beams_", string.Empty, StringComparison.Ordinal);
        if (core.EndsWith("_f32", StringComparison.Ordinal))
        {
            core = core[..^4];
        }

        return string.Concat(core.Split('_').Select(w => char.ToUpperInvariant(w[0]) + w[1..]));
    }

    // Given each function of the header, then it has a method (and an F32 overload for an _f32 name) or a named reason in the README.
    private static void Coverage(string header, string readme)
    {
        string text = Regex.Replace(File.ReadAllText(header), @"/\*.*?\*/", string.Empty, RegexOptions.Singleline);
        var names = Regex.Matches(text, @"\b(rm_beams_\w+)\s*\(")
            .Select(m => m.Groups[1].Value)
            .Where(n => !n.EndsWith("_t", StringComparison.Ordinal))
            .Distinct()
            .ToList();
        Require(names.Count >= 40, "header functions found: " + names.Count);
        string page = File.ReadAllText(readme);
        var methods = typeof(BeamMath).GetMethods(BindingFlags.Public | BindingFlags.Static);
        foreach (string name in names)
        {
            var found = methods.Where(m => m.Name == Pascal(name)).ToList();
            if (name.EndsWith("_f32", StringComparison.Ordinal))
            {
                Require(found.Any(m => m.GetParameters().Any(p => p.ParameterType.ToString().Contains("F32", StringComparison.Ordinal) || p.ParameterType == typeof(float))), name + " has no F32 overload");
            }
            else if (found.Count == 0)
            {
                Require(Regex.IsMatch(page, "`" + name + "`[^\\n]*\\bis not a method\\b"), name + " has neither a method nor a reason in README");
            }
        }

        Console.WriteLine("C# coverage: " + names.Count + " header functions have a method or a named reason");
    }

    // Given input that the library rejects, then an exception names the kind and fields, and the process goes on.
    private static void Errors()
    {
        var ex = Assert<BeamsException>(() => BeamMath.InfluenceReactionA(4.0, -1.0));
        Require(ex.Kind == ErrorKind.InvalidInput, "kind " + ex.Kind);
        Require(ex.Field == "load_x", "field " + ex.Field);
        Require(ex.Reason.Length > 0 && ex.Message.Contains("load_x", StringComparison.Ordinal), "reason");
        Require(ex.ArgumentPosition == 1, "position " + ex.ArgumentPosition);
        var f32 = Assert<BeamsException>(() => BeamMath.InfluenceReactionA(4.0f, -1.0f));
        Require(f32.Kind == ErrorKind.InvalidInput, "f32 kind");
        var nan = Assert<BeamsException>(() => BeamMath.Reactions(new Beam(BeamKind.SimplePoint, double.NaN, 1.0, 1.0, 0.0)));
        Require(nan.Kind == ErrorKind.InvalidInput, "nan kind");
        var ok = BeamMath.Reactions(new Beam(BeamKind.SimplePoint, 4.0, 2.0, 10.0, 0.0));
        Require(ok.ForceA == 5.0 && ok.ForceB == 5.0, "reactions after an error");
        Require(BeamMath.Version().Length > 0 && BeamMath.KindName(BeamKind.SimplePoint).Length > 0, "names");
        Console.WriteLine("C# errors: kind, fields and later calls agree");
    }

    private static T Assert<T>(Action action)
        where T : Exception
    {
        try
        {
            action();
        }
        catch (T ex)
        {
            return ex;
        }

        throw new InvalidOperationException("no " + typeof(T).Name);
    }

    // Given the worked examples, when BeamCheck is called, then the fields agree; an invalid input names its field.
    private static void WholeCheck()
    {
        var simple = BeamMath.BeamCheck(6.0, BeamCase.SimpleUniform, 0.0, 10000.0, 210e9, 8.356e-5, 0.15);
        Require(Math.Abs(simple.ForceA - 30000.0) < 1e-6 && Math.Abs(simple.MomentValue - 45000.0) < 1e-6, "simple span " + simple);
        Require(Math.Abs((simple.SpanRatio ?? 0.0) - 623.914666667) < 1e-6, "span ratio " + simple);
        var single = BeamMath.BeamCheck(6.0f, BeamCase.SimpleUniform, 0.0f, 10000.0f, 210e9f, 8.356e-5f, 0.15f);
        Require(Math.Abs(single.ForceA - 30000.0f) < 1.0f, "single precision " + single);
        var error = Assert<BeamsException>(() => BeamMath.BeamCheck(6.0, BeamCase.SimpleUniform, 0.0, 10000.0, 210e9, 8.356e-5, -0.15));
        Require(error.Field == "extreme_fibre", "field " + error.Field);
        Console.WriteLine("C# whole check: examples and error field agree");
    }

    // A call with loads inside nested arrays: a simple span with one point load gives equal reactions.
    private static void Stiffness()
    {
        var spans = new[] { new StiffnessSpan(4.0, 200.0, 1.0, [new Load(LoadKind.Point, 2.0, 10.0, 0.0, 0.0)]) };
        NodeSupport[] supports = [NodeSupport.Pinned, NodeSupport.Pinned];
        var solution = BeamMath.StiffnessSolve(spans, supports);
        Require(Math.Abs(solution.ForceA - 5.0) < 1e-9 && Math.Abs(solution.ForceB - 5.0) < 1e-9, "stiffness reactions " + solution);
        var response = BeamMath.StiffnessAt(spans, supports, 0, 2.0);
        Require(Math.Abs(response.Moment - 10.0) < 1e-9, "stiffness moment " + response);
        Console.WriteLine("C# stiffness: loads in spans reach the library");
    }

    // Given 4 threads, then each call gives the same result as on one thread, errors included.
    private static void Threads()
    {
        var beam = new Beam(BeamKind.SimpleUniform, 6.0, 3.0, 0.0, 0.0);
        var expected = BeamMath.At(beam, 1.5, 200.0, 2.0);
        var failures = new List<string>();
        var threads = Enumerable.Range(0, 4).Select(t => new Thread(() =>
        {
            try
            {
                for (int k = 0; k < 5000; k++)
                {
                    Require(BeamMath.At(beam, 1.5, 200.0, 2.0) == expected, "result differs");
                    Require(Assert<BeamsException>(() => BeamMath.InfluenceMoment(4.0, 1.0, -2.0)).Kind == ErrorKind.InvalidInput, "kind differs");
                }
            }
            catch (Exception ex)
            {
                lock (failures)
                {
                    failures.Add("thread " + t + ": " + ex.Message);
                }
            }
        })).ToList();
        threads.ForEach(t => t.Start());
        threads.ForEach(t => t.Join());
        Require(failures.Count == 0, string.Join("; ", failures));
        Console.WriteLine("C# threads: 4 threads agree");
    }

    private static int LoadFailChild()
    {
        try
        {
            BeamMath.Version();
        }
        catch (DllNotFoundException ex)
        {
            Console.WriteLine(ex.Message);
            return 0;
        }

        return 1;
    }

    // Given a bad RICEMATH_BEAMS_LIB, then the message names the variable and the expected file name.
    private static void LoaderMessage()
    {
        string? self = Assembly.GetExecutingAssembly().Location;
        var info = new ProcessStartInfo(Environment.ProcessPath ?? "dotnet") { RedirectStandardOutput = true, UseShellExecute = false };
        info.ArgumentList.Add(self);
        info.ArgumentList.Add("--load-fail");
        info.Environment["RICEMATH_BEAMS_LIB"] = Path.Combine(Path.GetTempPath(), "no-such-ricemath-beams-file");
        using var process = Process.Start(info) ?? throw new InvalidOperationException("no process");
        string output = process.StandardOutput.ReadToEnd();
        process.WaitForExit();
        Require(process.ExitCode == 0, "child exit " + process.ExitCode);
        Require(output.Contains("RICEMATH_BEAMS_LIB", StringComparison.Ordinal), "message lacks the variable: " + output);
        Require(output.Contains("ricemath_beams_capi", StringComparison.Ordinal), "message lacks the file name: " + output);
        Console.WriteLine("C# loader: the message names the variable and the file");
    }
}
