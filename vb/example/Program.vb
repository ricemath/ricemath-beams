Imports RiceMath.Beams

Module Program
    Sub Main()
        Dim beam As New Beam(BeamKind.SimplePoint, 4.0, 2.0, 10.0, 0.0)
        Dim result As BeamReactions = BeamMath.Reactions(beam)
        Console.WriteLine("left " & result.ForceA.ToString(Globalization.CultureInfo.InvariantCulture) & " kN, right " & result.ForceB.ToString(Globalization.CultureInfo.InvariantCulture) & " kN")
        Try
            BeamMath.InfluenceReactionA(4.0, -1.0)
        Catch ex As BeamsException
            Console.WriteLine(ex.Kind.ToString() & ": " & ex.Field & ": " & ex.Reason)
        End Try
    End Sub
End Module
