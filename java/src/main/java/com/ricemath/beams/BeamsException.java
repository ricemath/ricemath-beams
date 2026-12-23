package com.ricemath.beams;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A rejected input or failed native computation, with caller-owned C error detail. */
public final class BeamsException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** Native error kinds in ABI order. */
    public enum Kind {
        /** Success. */ OK,
        /** Invalid input. */ INVALID_INPUT,
        /** Wrong slice length. */ LENGTH_MISMATCH,
        /** No finite result. */ NO_VALUE,
        /** Null native argument. */ NULL_POINTER,
        /** Native panic. */ PANIC,
        /** Unknown native error. */ UNKNOWN_ERROR,
        /** Every output is unavailable. */ UNAVAILABLE,
        /** A non-finite value appeared. */ NON_FINITE;

        static Kind fromCode(int code) {
            int value = code & 255;
            return value < values().length ? values()[value] : UNKNOWN_ERROR;
        }
    }

    /** All fields of rm_beams_error_detail. Numeric fields are valid when their set bit is on.
     *
     * @param code encoded kind and argument position
     *
     * @param set valid field bits: expected=1, found=2, index=4, expectedValue=8, foundValue=16
     *
     * @param expected required count
     *
     * @param found actual count
     *
     * @param index failing element
     *
     * @param expectedValue required numeric value
     *
     * @param foundValue actual numeric value
     *
     * @param field core field name
     *
     * @param reason explanation
     */
    public record Detail(int code, int set, long expected, long found, long index,
                         double expectedValue, double foundValue, String field, String reason) implements java.io.Serializable {}

    /** Native kind retained for serialization. */
    private final Kind kind;
    /** Native detail retained for serialization. */
    private final Detail detail;

    BeamsException(MemorySegment m) { this(read(m)); }
    BeamsException(Kind kind, String field, String reason) {
        this(new Detail(kind.ordinal(), 0, 0, 0, 0, 0.0, 0.0, field, reason));
    }
    private BeamsException(Detail d) {
        super(Kind.fromCode(d.code()) + ": " + d.field() + ": " + d.reason() + " " + d);
        kind = Kind.fromCode(d.code());
        detail = d;
    }
    private static Detail read(MemorySegment m) {
        return new Detail(m.get(ValueLayout.JAVA_INT, 0), m.get(ValueLayout.JAVA_INT, 4),
            m.get(ValueLayout.JAVA_LONG, 8), m.get(ValueLayout.JAVA_LONG, 16), m.get(ValueLayout.JAVA_LONG, 24),
            m.get(ValueLayout.JAVA_DOUBLE, 32), m.get(ValueLayout.JAVA_DOUBLE, 40),
            m.asSlice(48, 32).getString(0), m.asSlice(80, 128).getString(0));
    }
    /** Returns the native error kind.
     * @return kind */
    public Kind kind() { return kind; }
    /** Returns all native detail fields.
     * @return immutable detail */
    public Detail detail() { return detail; }
}
