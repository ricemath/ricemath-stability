package com.ricemath.stability;

import java.lang.foreign.MemorySegment;
import java.lang.foreign.ValueLayout;

/** A rejected C call, with a copy of every error detail field. */
public final class StabilityException extends RuntimeException {
    private static final long serialVersionUID = 1L;

    /** C error categories, including success for the decoding helper. */
    public enum Kind {
        /** Ok. */
        OK,
        /** Invalid input. */
        INVALID_INPUT,
        /** Not finite. */
        NOT_FINITE,
        /** Not converged. */
        NOT_CONVERGED,
        /** Null pointer. */
        NULL_POINTER,
        /** Panic. */
        PANIC,
        /** Unknown error. */
        UNKNOWN_ERROR,
        /** Every output of a propagate call lost its uncertainty at a jump (C status 7). */
        JUMP,
        /** An output is unavailable and was read (raised by the binding, not a C status). */
        UNAVAILABLE,
    }

    /** Copied kind detail. */
    private final Kind kind;
    /** Copied position detail. */
    private final int position;
    /** Copied set detail. */
    private final int set;
    /** Copied expected detail. */
    private final long expected;
    /** Copied found detail. */
    private final long found;
    /** Copied index detail. */
    private final long index;
    /** Copied expectedValue detail. */
    private final double expectedValue;
    /** Copied foundValue detail. */
    private final double foundValue;
    /** Copied field detail. */
    private final String field;
    /** Copied reason detail. */
    private final String reason;

    StabilityException(int status, MemorySegment detail) {
        super(decode(status) + ": " + detail.asSlice(48, 32).getString(0)
            + ": " + detail.asSlice(80, 128).getString(0));
        kind = decode(status);
        position = (status >>> 8) - 1;
        set = detail.get(ValueLayout.JAVA_INT, 4);
        expected = detail.get(ValueLayout.JAVA_LONG, 8);
        found = detail.get(ValueLayout.JAVA_LONG, 16);
        index = detail.get(ValueLayout.JAVA_LONG, 24);
        expectedValue = detail.get(ValueLayout.JAVA_DOUBLE, 32);
        foundValue = detail.get(ValueLayout.JAVA_DOUBLE, 40);
        field = detail.asSlice(48, 32).getString(0);
        reason = detail.asSlice(80, 128).getString(0);
    }

    /** Raised by the binding when an unavailable output is read. */
    StabilityException(Kind kind, String field, String reason) {
        super(kind + ": " + field + ": " + reason);
        this.kind = kind;
        position = -1;
        set = 0;
        expected = 0;
        found = 0;
        index = 0;
        expectedValue = 0;
        foundValue = 0;
        this.field = field;
        this.reason = reason;
    }

    static Kind decode(int status) {
        int value = status & 255;
        if (value == 7) return Kind.JUMP;
        return value <= 6 ? Kind.values()[value] : Kind.UNKNOWN_ERROR;
    }

    /** Error kind.
     * @return the kind
     */
    public Kind kind() { return kind; }

    /** Zero-based C argument position, or -1.
     * @return the position
     */
    public int position() { return position; }

    /** Bit mask of populated optional detail fields.
     * @return the set
     */
    public int set() { return set; }

    /** Expected count, unsigned C bits.
     * @return the expected
     */
    public long expected() { return expected; }

    /** Found count, unsigned C bits.
     * @return the found
     */
    public long found() { return found; }

    /** Index, unsigned C bits.
     * @return the index
     */
    public long index() { return index; }

    /** Expected numeric value.
     * @return the expectedValue
     */
    public double expectedValue() { return expectedValue; }

    /** Found numeric value.
     * @return the foundValue
     */
    public double foundValue() { return foundValue; }

    /** Core input field name.
     * @return the field
     */
    public String field() { return field; }

    /** Core reason for the error.
     * @return the reason
     */
    public String reason() { return reason; }

}
