import re

h = open('capi/include/ricemath_stability.h').read()
fs = re.findall(r'int32_t rm_stability_(\w+)\(([^)]*)\);', h)


def camel(s):
    return ''.join(x.capitalize() for x in s.split('_'))


HEAD = '''//go:build cgo

package stabilitycgo

/*
#cgo CFLAGS: -I${SRCDIR}/../../capi/include
#cgo LDFLAGS: ${SRCDIR}/../../target/release/libricemath_stability_capi.a -ldl -lpthread -lm
#include "ricemath_stability.h"
*/
import "C"

import (
	"fmt"
	"strings"

	stability "github.com/ricemath/ricemath-stability-rust/go"
)

type (
	detail = C.rm_stability_error_detail
	real   interface{ ~float32 | ~float64 }
)

// fail maps a status code and its error record to the error of package stability.
// names holds the C argument names; the position in the code selects one.
func fail(code C.int32_t, d *detail, names string) error {
	kind, pos := int(code&255), int(code>>8)-1
	switch kind {
	case C.RM_STABILITY_INVALID_INPUT:
		name := C.GoString(&d.field[0])
		if all := strings.Fields(names); pos >= 0 && pos < len(all) {
			name = all[pos]
		}
		return &stability.InvalidInputError{Name: name, Reason: C.GoString(&d.reason[0])}
	case C.RM_STABILITY_NOT_FINITE:
		return &stability.NotFiniteError{}
	case C.RM_STABILITY_NOT_CONVERGED:
		return &stability.NotConvergedError{Steps: uint32(d.found)}
	}
	return fmt.Errorf("stabilitycgo: %s (status %d)", C.GoString(C.rm_stability_error_kind_name(code)), code)
}

// one runs a C function with a scalar result and its own error record.
func one[T, O real](names string, f func(*O, *detail) C.int32_t) (T, error) {
	var out O
	var d detail
	if code := f(&out, &d); code != 0 {
		return 0, fail(code, &d, names)
	}
	return T(out), nil
}

// two runs a C function with a pair of results and its own error record.
func two[T, O real](names string, f func(*O, *O, *detail) C.int32_t) ([2]T, error) {
	var out [2]O
	var d detail
	if code := f(&out[0], &out[1], &d); code != 0 {
		return [2]T{}, fail(code, &d, names)
	}
	return [2]T{T(out[0]), T(out[1])}, nil
}
'''
out = [HEAD]
table = []
for c, a in fs:
    if c.startswith('error_kind') or c == 'version' or c.endswith('_f32'):
        continue
    args = [x.strip() for x in a.split(',')]
    ins = [x.split()[-1] for x in args if not x.startswith(('double *', 'rm_stability', 'float *'))]
    nout = sum(1 for x in args if x.startswith('double *'))
    gn = camel(c)
    pars = []
    for i in ins:
        p = i.split('_')
        pars.append(p[0] + ''.join(x.capitalize() for x in p[1:]))
    names = ' '.join(ins)
    table.append(c + ' ' + gn)
    for suf, ct, gt in (('', 'double', 'float64'), ('F32', 'float', 'float32')):
        cc = 'rm_stability_' + c + ('_f32' if suf else '')
        call = ', '.join('C.%s(%s)' % (ct, p) for p in pars)
        plist = ', '.join(pars)
        if nout == 1:
            out.append('''// %s%s calls %s.
func %s%s(%s %s) (%s, error) {
	return one[%s]("%s", func(out *C.%s, d *detail) C.int32_t {
		return C.%s(%s, out, d)
	})
}
''' % (gn, suf, cc, gn, suf, plist, gt, gt, gt, names, ct, cc, call))
        else:
            out.append('''// %s%s calls %s.
func %s%s(%s %s) ([2]%s, error) {
	return two[%s]("%s", func(k, m *C.%s, d *detail) C.int32_t {
		return C.%s(%s, k, m, d)
	})
}
''' % (gn, suf, cc, gn, suf, plist, gt, gt, gt, names, ct, cc, call))
open('go/cgo/stabilitycgo.go', 'w').write('\n'.join(out))
open('go/cgo/names.txt', 'w').write('\n'.join(table))
print(len(table))
