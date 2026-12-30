package com.ricemath.beams;

import java.util.Arrays;
import java.util.List;

/** One output with an uncertainty: value, standard deviation and the gradient to the inputs.
 * An output can be unavailable (a jump within 2 standard deviations of an input); reading it then throws.
 *
 * @param value the value; has the same bits as the plain result
 * @param stdDev the standard deviation of the value
 * @param gradient the partial derivatives to the inputs, in the order of the plain method
 * @param warnings the warnings, for example near_limit with the input name
 * @param unavailableReason the reason when the output is unavailable, else null
 */
public record MeasuredOut(double value, double stdDev, double[] gradient, List<String> warnings, String unavailableReason) {
    /** Copies the arrays and lists. */
    public MeasuredOut {
        gradient = gradient.clone();
        warnings = List.copyOf(warnings);
    }

    /** Tests that this output is available.
     * @return true when value, stdDev and gradient can be read */
    public boolean isAvailable() { return unavailableReason == null; }

    private void check() {
        if (unavailableReason != null) {
            throw new BeamsException(BeamsException.Kind.UNAVAILABLE, "output", unavailableReason);
        }
    }

    /** Returns the value.
     * @return value
     * @throws BeamsException if the output is unavailable */
    @Override public double value() { check(); return value; }

    /** Returns the standard deviation.
     * @return standard deviation
     * @throws BeamsException if the output is unavailable */
    @Override public double stdDev() { check(); return stdDev; }

    /** Returns a copy of the gradient.
     * @return partial derivatives
     * @throws BeamsException if the output is unavailable */
    @Override public double[] gradient() { check(); return gradient.clone(); }

    @Override public String toString() {
        if (unavailableReason != null) return "unavailable (" + unavailableReason + ")";
        return value + " +/- " + stdDev + (warnings.isEmpty() ? "" : " warnings " + warnings)
            + " gradient " + Arrays.toString(gradient);
    }
}
