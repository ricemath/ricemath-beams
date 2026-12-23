package com.ricemath.beams;

/** A measured number: a value and its standard deviation, in the unit of the value.
 * A standard deviation of 0 is an exact input. For a temperature the standard deviation is a difference.
 *
 * @param value the nominal value
 * @param stdDev the standard deviation; finite and not negative
 */
public record Measured(double value, double stdDev) {
    /** Checks the standard deviation. */
    public Measured {
        if (!(stdDev >= 0.0) || Double.isInfinite(stdDev)) {
            throw new BeamsException(BeamsException.Kind.INVALID_INPUT, "std_dev", "must be finite and not negative");
        }
    }

    /** Makes an exact input.
     * @param x the exact value
     * @return a measured number with standard deviation 0
     */
    public static Measured exact(double x) { return new Measured(x, 0.0); }
}
