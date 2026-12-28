// DO NOT EDIT: this file is written by tools/gen_kotlin.py from the Java package.
package com.ricemath.stability.kotlin

import com.ricemath.stability.Measured as JavaMeasured

/**
 * A number with a standard uncertainty.
 *
 * @property value the value
 * @property stdDev the standard uncertainty: finite and not negative; 0 by default
 */
data class Measured(val value: Double, val stdDev: Double = 0.0) {
    /** Return the Java number with the same value and standard uncertainty. */
    fun toJava(): JavaMeasured = JavaMeasured(value, stdDev)
}
