package com.ricemath.beams;

/** Given the worked examples, when Java calls beamCheck, then the fields agree and bad input names its argument. */
public final class BeamCheckTest {
    private BeamCheckTest() {}

    private static void near(double got, double want) {
        if (Math.abs(got / want - 1) > 1e-9) throw new AssertionError(got + " vs " + want);
    }

    /** Runs the checks. @param args unused */
    public static void main(String[] args) {
        var c = Beams.beamCheck(6.0, 1, 0.0, 10000.0, 210e9, 8.356e-5, 0.15);
        near(c.reactions()[0], 30000.0);
        near(c.largestShear(), 30000.0);
        near(c.moment(), 45000.0);
        near(c.deflection(), -0.00961669971962);
        near(c.stress(), 80780277.6448);
        near(c.spanRatio(), 623.914666667);
        var k = Beams.beamCheck(2.0, 2, 2.0, 5000.0, 11e9, 0.1 * Math.pow(0.2, 3) / 12, 0.1);
        near(k.moment(), -10000.0);
        near(k.spanRatio(), 110.0);
        if (Beams.beamCheck(6.0, 1, 0.0, 0.0, 210e9, 8.356e-5, 0.15).hasSpanRatio()) throw new AssertionError("ratio");
        try {
            Beams.beamCheck(6.0, 1, 0.0, 1.0, 210e9, 8.356e-5, 0.0);
            throw new AssertionError("no error");
        } catch (BeamsException ex) {
            if (!"extreme_fibre".equals(ex.detail().field())) throw new AssertionError(ex.detail().field());
        }
        System.out.println("Java beamCheck: ok");
    }
}
