package com.ricemath.beams;

/** The complete example printed on the user page. */
public final class Example {
    private Example() {}
    /** Prints reactions and one handled input error. @param args unused */
    public static void main(String[] args) {
        var beam = new Beams.Beam(0, 4.0, 2.0, 10.0, 0.0);
        var result = Beams.reactions(beam);
        System.out.println("left " + result.forceA() + " kN, right " + result.forceB() + " kN");
        try {
            Beams.influenceReactionA(4.0, -1.0);
        } catch (BeamsException ex) {
            System.out.println(ex.kind() + ": " + ex.detail().field() + ": " + ex.detail().reason());
        }
    }
}
