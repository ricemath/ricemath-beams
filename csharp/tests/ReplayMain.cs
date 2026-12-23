// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Globalization;
using System.Reflection;
using RiceMath.Beams;

namespace RiceMath.Beams.Tests;

/// <summary>Replays the results of the C library for the fixture rows: each result agrees bit for bit, errors agree in kind.</summary>
internal static partial class Replay
{
    private static readonly string[] BeamNames =
    [
        "simple_point", "simple_uniform", "simple_partial_uniform", "simple_triangular", "simple_couple",
        "simple_end_moments", "cantilever_point", "cantilever_uniform", "cantilever_end_couple",
        "cantilever_partial_uniform", "cantilever_triangular", "fixed_point", "fixed_uniform", "propped_point",
        "propped_uniform", "overhang_point", "overhang_uniform",
    ];

    private static readonly Dictionary<string, int> BeamKinds =
        BeamNames.Select((name, index) => (name, index)).ToDictionary(p => p.name, p => p.index);

    internal static void RunFile(string path, int threads)
    {
        var rows = new List<string[]>();
        int end = -1;
        foreach (string line in File.ReadAllLines(path))
        {
            if (line.StartsWith("END ", StringComparison.Ordinal))
            {
                end = int.Parse(line[4..], CultureInfo.InvariantCulture);
            }
            else if (line.Length > 0)
            {
                string[] row = line.Split('\t');
                if (row.Length != 9 || row[0] != "R")
                {
                    throw new InvalidOperationException("bad row: " + line);
                }

                rows.Add(row);
            }
        }

        if (end != rows.Count || rows.Count < 1000)
        {
            throw new InvalidOperationException("incomplete replay: " + rows.Count + " / " + end);
        }

        var failures = new List<string>();
        var workers = Enumerable.Range(0, threads).Select(t => new Thread(() =>
        {
            for (int k = t; k < rows.Count; k += threads)
            {
                try
                {
                    Check(rows[k]);
                }
                catch (Exception ex)
                {
                    lock (failures)
                    {
                        failures.Add(string.Join('\t', rows[k]) + "\n" + ex.Message);
                    }

                    return;
                }
            }
        })).ToList();
        workers.ForEach(w => w.Start());
        workers.ForEach(w => w.Join());
        if (failures.Count > 0)
        {
            throw new InvalidOperationException(failures[0]);
        }

        Console.WriteLine("C# replay: " + rows.Count + " rows on " + threads + " thread(s), identical bits and error kinds");
    }

    private static double[] Empty(object unused) => unused is null ? [] : [];

    private static void Check(string[] row)
    {
        bool single = row[1] == "f32";
        double[] a = row[5] == "-"
            ? []
            : row[5].Split(',').Select(v => BitConverter.UInt64BitsToDouble(ulong.Parse(v, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray();
        int expectedKind = int.Parse(row[6], CultureInfo.InvariantCulture);
        try
        {
            object value = single ? RunF32(row[2], row[3], a) : Run(row[2], row[3], a);
            if (expectedKind != 0)
            {
                throw new InvalidOperationException("expected error kind " + expectedKind);
            }

            var flat = new List<double>();
            Flatten(value, flat);
            string bits = flat.Count == 0 ? "-" : string.Join(",", flat.Select(v => BitConverter.DoubleToUInt64Bits(v).ToString("x16", CultureInfo.InvariantCulture)));
            if (bits != row[7])
            {
                throw new InvalidOperationException("got " + bits);
            }
        }
        catch (BeamsException ex)
        {
            if ((int)ex.Kind != expectedKind)
            {
                throw new InvalidOperationException("error kind " + ex.Kind + ": " + ex.Message);
            }

            if (row[8] != "-" && row[8] != ex.Field)
            {
                throw new InvalidOperationException("error field " + ex.Field);
            }
        }
    }

    private static void Flatten(object value, List<double> result)
    {
        switch (value)
        {
            case double d:
                result.Add(d);
                break;
            case float f:
                result.Add(f);
                break;
            case Array array:
                foreach (object? item in array)
                {
                    Flatten(item!, result);
                }

                break;
            default:
                foreach (var p in value.GetType().GetProperties(BindingFlags.Public | BindingFlags.Instance).Where(p => p.DeclaringType == value.GetType() && p.Name != "EqualityContract"))
                {
                    Flatten(p.GetValue(value)!, result);
                }

                break;
        }
    }
}
