import re
p = 'capi/src/measured.rs'
s = open(p).read()
s = s.replace("    call: Propagate<T>,\n) -> i32 {", "    call: Propagate<T>,\n    zero: T,\n) -> i32 {")
s = s.replace("    let mut v = [values.first().copied().unwrap_or_else(|| unreachable_zero()); M];", "    let mut v = [zero; M];")
s = re.sub(r"const fn unreachable_zero.*?\n}\n\n", "", s, flags=re.S)
s = s.replace("propagate::$p)\n", "propagate::$p, 0.0)\n")
src = open('capi/src/propagate.rs').read()
pair = {'plate_k_compression', 'plate_k_biaxial', 'euler_load_foundation', 'stability_functions', 'plate_k_compression_clamped'}
out = []
for m in re.finditer(r'^prop! \{"[^"\n]*", (\w+), (\w+), \[([^\]]*)\], \d+, (\w+)', src, re.M):
    n64, n32, args, kind = m.groups()
    base = n64[:-len('_propagate')]
    plain = base[len('rm_stability_'):]
    outs = 'out_k, out_m' if plain in pair else 'out'
    out.append('measured! {"Measured form of `%s`: measured inputs in plain order, measured outputs, then detail.", %s_u, %s_f32_u, %s, %s, [%s], [%s]}' % (base, base, base, n64, n32, args, outs))
s += "\n// GENERATED-LIST-BELOW\n" + "\n".join(out) + "\n"
open(p, 'w').write(s)
print(len(out))
