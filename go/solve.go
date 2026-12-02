package stability

const maxSteps uint32 = 2200

func bisect[T Float](f func(T) T, lo, hi T) (T, error) {
	a, b := lo, hi
	fa, fb := f(a), f(b)
	if fa == 0 {
		return a, nil
	}
	if fb == 0 {
		return b, nil
	}
	if fa >= 0 || fb <= 0 || isNaN(fa) || isNaN(fb) {
		return 0, &NotConvergedError{Steps: 0}
	}
	for step := uint32(0); step < maxSteps; step++ {
		m := a + T((b-a)*0.5)
		if m <= a || m >= b {
			if abs(fa) <= abs(fb) {
				return a, nil
			}
			return b, nil
		}
		fm := f(m)
		switch {
		case fm < 0:
			a, fa = m, fm
		case fm > 0:
			b, fb = m, fm
		case fm == 0:
			return m, nil
		default:
			return 0, &NotConvergedError{Steps: step}
		}
	}
	return 0, &NotConvergedError{Steps: maxSteps}
}
