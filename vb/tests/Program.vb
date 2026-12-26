Imports System.Globalization
Imports System.IO
Imports System.Reflection
Imports System.Text.RegularExpressions
Imports RiceMath.Beams

' Test program of the Visual Basic examples. Arguments: replay file, C header folder, page, uncertain data file.
Module Program
    Private Failures As Integer

    Private Sub Check(ok As Boolean, what As String)
        If Not ok Then
            Failures += 1
            Console.Error.WriteLine("FAIL: " & what)
        End If
    End Sub

    Private Function Bits(text As String) As Double()
        If text = "-" Then Return New Double() {}
        Return text.Split(","c).Select(Function(h) BitConverter.Int64BitsToDouble(Long.Parse(h, NumberStyles.HexNumber, CultureInfo.InvariantCulture))).ToArray()
    End Function

    Private Function Row(rows As List(Of String()), precision As String, fn As String, what As String, failing As Boolean) As String()
        For Each r In rows
            If r(1) = precision AndAlso r(2) = fn AndAlso r(3) = what AndAlso (r(6) <> "0") = failing Then Return r
        Next
        Throw New InvalidOperationException("no replay row for " & fn)
    End Function

    Private Sub SameBits(actual As Double, expected As Double, what As String)
        Check(BitConverter.DoubleToInt64Bits(actual) = BitConverter.DoubleToInt64Bits(expected), what & ": " & actual.ToString("R", CultureInfo.InvariantCulture) & " <> " & expected.ToString("R", CultureInfo.InvariantCulture))
    End Sub

    Function Main(args As String()) As Integer
        If args.Length < 4 Then
            Console.Error.WriteLine("usage: replay-file header-folder page uncertain-file")
            Return 2
        End If
        Dim rows As New List(Of String())
        For Each line In File.ReadAllLines(args(0))
            If line.StartsWith("R" & vbTab, StringComparison.Ordinal) Then rows.Add(line.Split(vbTab(0)))
        Next
        Check(rows.Count >= 1000, "the replay file has rows")

        ' Numbers only (Double).
        Dim r As String() = Row(rows, "f64", "influence_reaction_a", "value", False)
        Dim a As Double() = Bits(r(5))
        SameBits(BeamMath.InfluenceReactionA(a(0), a(1)), Bits(r(7))(0), "numbers only")

        ' Single.
        r = Row(rows, "f32", "influence_reaction_a", "value", False)
        a = Bits(r(5))
        Dim single1 As Single = BeamMath.InfluenceReactionA(CSng(a(0)), CSng(a(1)))
        SameBits(CDbl(single1), Bits(r(7))(0), "Single")

        ' Array (axles and spacings).
        r = Row(rows, "f64", "moving_max_moment", "value", False)
        a = Bits(r(5))
        Dim n As Integer = CInt(a(1))
        Dim ns As Integer = CInt(a(2))
        Dim axles As Double() = a.Skip(3).Take(n).ToArray()
        Dim spacings As Double() = a.Skip(3 + n).Take(ns).ToArray()
        Dim moving As MovingMoment = BeamMath.MovingMaxMoment(a(0), axles, spacings)
        Dim expected As Double() = Bits(r(7))
        SameBits(moving.Value, expected(0), "array value")
        SameBits(moving.Section, expected(1), "array section")
        SameBits(moving.Front, expected(2), "array front")

        ' Structure (record).
        r = Row(rows, "f64", "simple_point", "reactions", False)
        a = Bits(r(5))
        Dim beam As New Beam(BeamKind.SimplePoint, a(0), a(1), a(2), 0.0)
        Dim reactions As BeamReactions = BeamMath.Reactions(beam)
        expected = Bits(r(7))
        SameBits(reactions.ForceA, expected(0), "structure force a")
        SameBits(reactions.ForceB, expected(1), "structure force b")
        SameBits(reactions.MomentA, expected(2), "structure moment a")
        SameBits(reactions.MomentB, expected(3), "structure moment b")

        ' Measured number with a standard deviation.
        Dim reference As String() = Nothing
        For Each line In File.ReadLines(args(3))
            If line.StartsWith("influence_reaction_a" & vbTab, StringComparison.Ordinal) Then
                Dim c As String() = line.Split(vbTab(0))
                If c(3) = "none" Then
                    reference = c
                    Exit For
                End If
            End If
        Next
        Check(reference IsNot Nothing, "uncertain reference row")
        If reference IsNot Nothing Then
            Dim v As Double() = reference(1).Split(","c).Select(Function(x) Double.Parse(x, CultureInfo.InvariantCulture)).ToArray()
            Dim s As Double() = reference(2).Split(","c).Select(Function(x) Double.Parse(x, CultureInfo.InvariantCulture)).ToArray()
            Dim u As Uncertain = BeamMath.InfluenceReactionA(New Measured(v(0), s(0)), New Measured(v(1), s(1)))
            Dim sd As Double = Double.Parse(reference(5), CultureInfo.InvariantCulture)
            Check(u.IsAvailable, "uncertain result is available")
            Check(Math.Abs(u.StdDev - sd) <= 1.0E-9 * Math.Abs(sd), "standard deviation " & u.StdDev.ToString("R", CultureInfo.InvariantCulture))
            SameBits(u.Value, BeamMath.InfluenceReactionA(v(0), v(1)), "uncertain value equals plain value")
            Check(u.Warnings.Count = 0, "no warning for this input")
        End If

        ' One rejected input: the exception has the kind and the field; the process goes on.
        r = Row(rows, "f64", "influence_reaction_a", "value", True)
        a = Bits(r(5))
        Dim caught As Boolean = False
        Try
            BeamMath.InfluenceReactionA(a(0), a(1))
        Catch ex As BeamsException
            caught = True
            Check(CInt(ex.Kind) = Integer.Parse(r(6), CultureInfo.InvariantCulture), "error kind " & ex.Kind.ToString())
            Check(ex.Field = r(8), "error field " & ex.Field)
        End Try
        Check(caught, "the rejected input throws")

        ' The C headers have functions; each function name of the page is in the assembly.
        Dim count As Integer = 0
        For Each header In Directory.GetFiles(args(1), "ricemath_beams*.h")
            count += Regex.Matches(File.ReadAllText(header), "\brm_beams_[a-z0-9_]+\s*\(").Count
        Next
        Check(count > 0, "no function found in the C headers")
        Dim methods As New HashSet(Of String)(GetType(BeamMath).GetMethods(BindingFlags.Public Or BindingFlags.Static).Select(Function(m) m.Name))
        Dim names As Integer = 0
        For Each line In File.ReadLines(args(2))
            If line.StartsWith("| `", StringComparison.Ordinal) Then
                For Each m As Match In Regex.Matches(line.Split("|"c)(1), "`([A-Z][A-Za-z0-9]*)\(\)`")
                    names += 1
                    Check(methods.Contains(m.Groups(1).Value), "the page names " & m.Groups(1).Value & " that is not in the assembly")
                Next
            End If
        Next
        Check(names > 0, "the page names no function")

        If Failures > 0 Then
            Console.Error.WriteLine("Visual Basic tests failed: " & Failures)
            Return 1
        End If
        Console.WriteLine("Visual Basic tests: numbers, Single, array, structure, measured number, error, header and page names agree")
        Return 0
    End Function
End Module
