package com.ricemath.stability;

/** Checks that plain calls with double and float arguments stay unambiguous and keep their bits. */
public final class PlainCallTest {
    private PlainCallTest() {}

    private static void check(boolean ok, String message) {
        if (!ok) throw new AssertionError(message);
    }

    private static long bits(double x) {
        return Double.doubleToRawLongBits(x);
    }

    /** Run all checks; any failed assertion exits unsuccessfully.
     * @param args unused
     */
    public static void main(String[] args) {
        double d = Stability.eulerLoad(200000.0, 8.0, 4.0);
        float fe = 200000.0f;
        float fi = 8.0f;
        float fl = 4.0f;
        // All-float arguments select the float overload; the result is a float, with no cast.
        float single = Stability.eulerLoad(fe, fi, fl);
        check(Math.abs(single - d) <= 1e-6 * Math.abs(d), "float overload agrees with the double overload");
        // Mixed arguments widen to double and select the double overload: no ambiguity.
        double mixed = Stability.eulerLoad(fe, 8.0, fl);
        check(bits(d) == bits(mixed), "mixed call gives the bits of the double call");
        // int literals widen to float, the most specific overload, as before: same bits as the float call.
        float fromInts = Stability.eulerLoad(200000, 8, 4);
        check(Float.floatToRawIntBits(fromInts) == Float.floatToRawIntBits(single), "int literals give the same bits");
        double stress = Stability.eulerStress(200000.0, 100.0);
        check(bits(Stability.eulerStress(200000.0, 100.0f)) == bits(stress), "stress mixed bits");
        float stressF = Stability.eulerStress(200000.0f, 100.0f);
        check(Math.abs(stressF - stress) <= 1e-6 * Math.abs(stress), "stress float agrees");
        double plain = Stability.eulerSlenderness(100.0, 2.0);
        check(bits(Stability.eulerSlenderness(100.0, 2.0f)) == bits(plain), "slenderness mixed bits");
        // The uncertain overload runs beside the plain one, and its value keeps the plain bits.
        UncertainResult u = Stability.eulerLoad(Measured.exact(200000.0), Measured.exact(8.0), Measured.exact(4.0));
        check(bits(u.value()) == bits(d), "uncertain value keeps the plain bits");
        System.out.println("plain calls: passed");
    }
}
