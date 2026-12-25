/* Argument shapes of the uncertain worksheet functions: N<n> has n values, n standard
 * deviations and one correlation operand (a cell range or nothing). */
#ifndef RICEMATH_XLL_U_SHAPES_H
#define RICEMATH_XLL_U_SHAPES_H
#define N1_TYPE "QBBQ$"
#define N2_TYPE "QBBBBQ$"
#define N3_TYPE "QBBBBBBQ$"
#define N4_TYPE "QBBBBBBBBQ$"
#define N6_TYPE "QBBBBBBBBBBBBQ$"
#define N1_COUNT 1
#define N2_COUNT 2
#define N3_COUNT 3
#define N4_COUNT 4
#define N6_COUNT 6
#define N1_PARAMS double, double, const XLOPER12 *
#define N2_PARAMS double, double, double, double, const XLOPER12 *
#define N3_PARAMS double, double, double, double, double, double, const XLOPER12 *
#define N4_PARAMS double, double, double, double, double, double, double, double, const XLOPER12 *
#define N6_PARAMS double, double, double, double, double, double, double, double, double, double, double, double, const XLOPER12 *
#define N1_ARGS double a, double sa, const XLOPER12 *corr
#define N2_ARGS double a, double b, double sa, double sb, const XLOPER12 *corr
#define N3_ARGS double a, double b, double c, double sa, double sb, double sc, const XLOPER12 *corr
#define N4_ARGS double a, double b, double c, double d, double sa, double sb, double sc, double sd, const XLOPER12 *corr
#define N6_ARGS double a, double b, double c, double d, double e, double f, double sa, double sb, double sc, double sd, double se, double sf, const XLOPER12 *corr
#define N1_VLIST a
#define N2_VLIST a, b
#define N3_VLIST a, b, c
#define N4_VLIST a, b, c, d
#define N6_VLIST a, b, c, d, e, f
#define N1_SLIST sa
#define N2_SLIST sa, sb
#define N3_SLIST sa, sb, sc
#define N4_SLIST sa, sb, sc, sd
#define N6_SLIST sa, sb, sc, sd, se, sf
/* Arrays v and s of the harness, in the same shapes. */
#define N1_VCALL v[0]
#define N2_VCALL v[0], v[1]
#define N3_VCALL v[0], v[1], v[2]
#define N4_VCALL v[0], v[1], v[2], v[3]
#define N6_VCALL v[0], v[1], v[2], v[3], v[4], v[5]
#define N1_UCALL v[0], s[0]
#define N2_UCALL v[0], v[1], s[0], s[1]
#define N3_UCALL v[0], v[1], v[2], s[0], s[1], s[2]
#define N4_UCALL v[0], v[1], v[2], v[3], s[0], s[1], s[2], s[3]
#define N6_UCALL v[0], v[1], v[2], v[3], v[4], v[5], s[0], s[1], s[2], s[3], s[4], s[5]
#define OUTS1 &p[0]
#define OUTS2 &p[0], &p[1]
#endif
