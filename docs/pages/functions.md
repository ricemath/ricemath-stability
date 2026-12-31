# ricemath-stability

**Languages:** [Rust](https://github.com/ricemath/ricemath-stability/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-stability/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-stability/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-stability/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-stability/blob/main/docs/c-api.md) | [R](https://github.com/ricemath/ricemath-stability/blob/main/r/README.md) | [Perl](https://github.com/ricemath/ricemath-stability/blob/main/docs/perl.md) | [Java](https://github.com/ricemath/ricemath-stability/blob/main/java/README.md) | [Ada](https://github.com/ricemath/ricemath-stability/blob/main/docs/ada.md) | [Kotlin](https://github.com/ricemath/ricemath-stability/blob/main/kotlin/README.md) | [Fortran](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md) | [COBOL](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md) | [MATLAB and Octave](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md) | [C# and .NET](https://github.com/ricemath/ricemath-stability/blob/main/csharp/README.md) | [Excel](https://github.com/ricemath/ricemath-stability/blob/main/docs/excel-xll.md) | [PHP](https://github.com/ricemath/ricemath-stability/blob/main/php/README.md) | [Swift](https://github.com/ricemath/ricemath-stability/blob/main/swift/README.md) | [Visual Basic](https://github.com/ricemath/ricemath-stability/blob/main/vb/README.md)

## In plain words

ricemath-stability tells you when a slim part under load stops being stable. Give it sizes, material values and loads, and it gives back the force, stress or length at which the part buckles.

## Number types

Each function `name` takes `f64`. `name_f32` takes `f32` and rounds each input one time before calculation. `name_u` takes measured numbers. `name_ratio` takes integers and exact ratios. A ratio result is exact when the function uses only addition, subtraction, multiplication, division, and whole powers without cases; otherwise it gives the plain `f64` result. An integer that `f64` cannot hold is an error. The list is in `docs/number-forms.tsv`.

For example, `euler_load(200_000.0_f64, 8.0, 4.0)` gives `986960.4401089358`; `euler_load_f32(200_000.0_f32, 8.0, 4.0)` gives about `986960.44`. `euler_load_u` returns a measured result. `euler_load_ratio(200_000_i64, 8_i64, 4_i64)` gives the same `f64` result because Euler's formula contains pi.

[Buckling](https://en.wikipedia.org/wiki/Buckling) is a sudden sideways bend or twist of a part under push, even when the material is still strong. A thin ruler that you push on its ends does this. The library has no design rules and no safety factors: it gives the pure physical values.

**What you can do with it:**

- Find the force at which a straight column starts to bend sideways: [euler_load](#euler_load).
- Turn a [slenderness](https://en.wikipedia.org/wiki/Slenderness_ratio) into a failure stress, or a stress into a slenderness: [euler_stress](#euler_stress), [euler_slenderness](#euler_slenderness).
- See how a small offset of the load raises the largest stress in a column: [secant_max_stress](#secant_max_stress), [secant_yield_stress](#secant_yield_stress).
- Get one failure stress for short and long columns: [johnson_stress](#johnson_stress), [rankine_stress](#rankine_stress).
- Find the <abbr title="the share of its real length at which a column in a frame behaves like a pinned column">effective length factor</abbr> of a column in a steel frame: [k_braced](#k_braced), [k_sway](#k_sway).
- Check twisting, and bending with twisting, of <abbr title="sections that are not closed tubes, such as angles and channels">open sections</abbr>: [torsional_load](#torsional_load), [flexural_torsional_load](#flexural_torsional_load).
- Find the moment at which a deep beam falls sideways: [ltb_moment](#ltb_moment).
- Find the stress at which a flat plate buckles: [plate_k_compression](#plate_k_compression), [plate_critical_stress](#plate_critical_stress).
- Find how much a compression force makes the bending of a beam-column grow: [amplification_uniform_load](#amplification_uniform_load).

**Who uses it:**

- Structural engineers check that the columns and beams of a building do not buckle.
- Mechanical engineers check slim rods, struts and thin panels in machines and vehicles.
- Students check hand calculations from a mechanics course.
- Software authors put these formulas inside design and teaching tools.

**Main topics:**

- [Euler buckling](https://en.wikipedia.org/wiki/Euler%27s_critical_load): the force at which a perfect, straight column bends sideways.
- [Slenderness ratio](https://en.wikipedia.org/wiki/Slenderness_ratio): how slim a column is. A slim column buckles under a small force.
- Rules for short and medium columns: [Johnson's parabolic formula](https://en.wikipedia.org/wiki/Johnson%27s_parabolic_formula) and the Rankine-Gordon formula (see [Words to know](#words-to-know)). Both join yielding to sideways bending.
- [Eccentric load](https://en.wikipedia.org/wiki/Buckling) on a column: the secant formula gives the stress when the push misses the centre line (see [Words to know](#words-to-know)).
- [Lateral-torsional buckling](https://en.wikipedia.org/wiki/Buckling): a deep, narrow [beam](https://en.wikipedia.org/wiki/Beam_%28structure%29) twists and falls sideways.
- [Torsion](https://en.wikipedia.org/wiki/Torsion_%28mechanics%29) and bending with twisting of open sections, such as angles and channels.
- Buckling of flat [plates](https://en.wikipedia.org/wiki/Plate_%28structure%29): a thin panel that is pushed along its edges ripples into half waves.
- Beam-columns and the [P-delta effect](https://en.wikipedia.org/wiki/P-delta_effect): a member that bends and is also pushed along its length. The push acts on the bent shape and adds to the bending.

**A small example.** A steel column has an [elastic modulus](https://en.wikipedia.org/wiki/Young%27s_modulus) `e` of 200 GPa (200e9 Pa) and a [second moment of area](https://en.wikipedia.org/wiki/Second_moment_of_area) `i` of 8e-6 m<sup>4</sup>. Its <abbr title="the length of an equal column with pinned ends">effective length</abbr> is 4 m, and its ends are <abbr title="ends that can turn freely but cannot move sideways">pinned</abbr>. This call gives the buckling force:

```rust
let p = ricemath_stability::euler_load(200e9_f64, 8e-6, 4.0).unwrap();
// p = 986 960.44 N, about 986.96 kN
```

Use one set of units for all inputs. Each function gives an error, and not a wrong number, when an input is outside its range.

## Words to know

- **[Buckling](https://en.wikipedia.org/wiki/Buckling):** a sudden sideways bend or twist of a part that is under push.
- **[Column](https://en.wikipedia.org/wiki/Column):** a straight part that carries a push along its length.
- **[Stress](https://en.wikipedia.org/wiki/Stress_%28mechanics%29):** force divided by area. Use one unit, for example Pa, for all stresses.
- **[Elastic modulus](https://en.wikipedia.org/wiki/Young%27s_modulus) (`e`):** how stiff a material is when you stretch or push it.
- **[Shear modulus](https://en.wikipedia.org/wiki/Shear_modulus) (`g`):** how stiff a material is when you twist or slide it.
- **[Yield stress](https://en.wikipedia.org/wiki/Yield_%28engineering%29):** the stress at which a material starts to deform for good.
- **[Second moment of area](https://en.wikipedia.org/wiki/Second_moment_of_area) (`i`):** a number for a cross-section that tells how well it resists bending.
- **[Radius of gyration](https://en.wikipedia.org/wiki/Radius_of_gyration):** a length from the cross-section; a wide section has a larger one.
- **[Slenderness](https://en.wikipedia.org/wiki/Slenderness_ratio):** effective length divided by radius of gyration. A larger number means a slimmer column.
- **Effective length:** the length of an equal column with pinned ends. The end supports change it. It is a factor `K` times the real length.
- **[Euler load](https://en.wikipedia.org/wiki/Euler%27s_critical_load):** the force at which a perfect, straight, elastic column starts to bend sideways.
- **<abbr title="how far the line of the load is from the centre line of the column">Eccentricity</abbr>:** the distance between the line of the load and the centre line of the column.
- **[Torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) (`j`):** how well a section resists twisting.
- **<abbr title="a property of an open section that tells how well it resists the flat cross-section bending out of its plane when it twists">Warping constant</abbr> (`cw`):** how well an open section resists the bending of its flat cross-section out of its plane when it twists.
- **<abbr title="the point of a section where a force causes no twist">Shear centre</abbr>:** the point of a section where a force causes no twist.
- **[Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio) (`nu`):** how much a material gets thinner when you stretch it.
- **[Aspect ratio](https://en.wikipedia.org/wiki/Aspect_ratio):** length of a plate divided by its width.
- **<abbr title="one bulge of the rippled shape of a buckled plate">Half wave</abbr>:** one bulge of a buckled plate.
- **[Moment](https://en.wikipedia.org/wiki/Bending_moment):** a bending effect, force times distance.
- **[Johnson parabola](https://en.wikipedia.org/wiki/Johnson%27s_parabolic_formula):** a rule for columns that are short enough to yield before they bend sideways. It is a parabola that meets the Euler curve with the same slope.
- **<abbr title="a rule that blends yielding and sideways bending into one smooth curve: one over the stress is one over the yield stress plus one over the Euler stress">Rankine-Gordon formula</abbr>:** a second rule for columns, with one smooth curve.
- **<abbr title="the formula for the largest stress in a column whose load is off the centre line; it has the secant, one over the cosine, in it">Secant formula</abbr>:** the formula for a column with an offset load.
- **[Bisection](https://en.wikipedia.org/wiki/Bisection_method):** a root search that halves an interval again and again. Some functions use it.

## How the parts fit together

![Map of the function groups: the effective length factor feeds euler_load, euler_stress limits the secant functions, torsional_load feeds flexural_torsional_*, and the beam and plate groups stand alone.](../images/call-map.svg)

- **Column buckling:** [euler_load](#euler_load) takes the section and the effective length. [euler_stress](#euler_stress) and [euler_slenderness](#euler_slenderness) work with slenderness and stress. Use the stress pair when you know the slenderness and not the section.
- **Frame columns:** call [k_braced](#k_braced) or [k_sway](#k_sway) first. Multiply the factor `K` by the real length. Pass the result as `l_eff` to [euler_load](#euler_load).
- **Offset load or yielding:** [euler_stress](#euler_stress) gives the upper limit of the average stress for [secant_max_stress](#secant_max_stress). [secant_yield_stress](#secant_yield_stress) is its reverse. [johnson_stress](#johnson_stress) and [rankine_stress](#rankine_stress) are two other rules for the failure stress. Use one of the two, not both. [johnson_transition](#johnson_transition) tells where the Johnson rule hands over to the Euler stress.
- **Twisting:** [euler_load](#euler_load) gives each bending load `py` (and `px`). [torsional_load](#torsional_load) gives the twisting load `pz`. Pass them to [flexural_torsional_symmetric](#flexural_torsional_symmetric) (one axis of symmetry) or [flexural_torsional_load](#flexural_torsional_load) (no symmetry).
- **Beams:** [ltb_moment](#ltb_moment) gives the moment for a span. [ltb_length](#ltb_length) gives the span for a moment.
- **Plates:** call [plate_k_compression](#plate_k_compression) (or [plate_k_biaxial](#plate_k_biaxial) when the plate is also loaded across its width). Pass `k` to [plate_critical_stress](#plate_critical_stress).
- **Beam-columns:** divide the axial force by the Euler load of the member to get `p`. Pass `p` to the amplification function that fits the sideways load.
- **Many inputs:** [euler_load_batch](#euler_load_batch), [euler_stress_batch](#euler_stress_batch) and [euler_slenderness_batch](#euler_slenderness_batch) run the three Euler functions on slices.

![Johnson parabola and Euler curve: failure stress against slenderness for yield stress 250 and modulus 200000. The two curves meet at slenderness 125.7 where the stress is 125.](../images/column-curves.svg)

## Column buckling (Euler)

For the uncertain form of each function, read the [guide on numbers with an uncertainty](../guide/numbers-with-an-uncertainty.md).

### euler_load

**In plain words:** Tells you the force at which a long, thin, straight column starts to bend sideways. You need it when you check that a column is not too slim for its load.

**Result:** The critical force, in the force unit that fits `e` and the lengths.

**It fails when:** `e`, `i` or `l_eff` is not finite or is 0 or less; or the result is too large for the number type.

**Uncertain form:** Call `euler_load_u` (Rust, Go `EulerLoadU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (e,i,l_eff > 0). The result has no seam, so a jump does not occur.

**Method:** Euler's elastic buckling formula: pi squared times stiffness over effective length squared.

**Sources:** Timoshenko and Gere (1961) (not read); Euler (1744) (not read). Method: `docs/methods/euler.md#euler_load`. Status: complete.

**More detail:** This is the smallest push at which a perfect, straight column can stay in a bent shape. Below it the column stays straight. The formula is `P = pi^2 * e * i / l_eff^2`. If you double the effective length, the load drops to a quarter. The idea comes from Leonhard Euler, and it is called [Euler's critical load](https://en.wikipedia.org/wiki/Euler%27s_critical_load). Pass the effective length (the factor `K` times the length), not the plain span. With `e` = 200 GPa, `i` = 8e-6 m^4 and `l_eff` = 4 m, the doc test gives 986 960.44 N.

![A straight column under a push P, and the same column bent by buckling. The effective length is the distance between the points of zero bending.](../images/column-buckling.svg)

**How it fits:** Get the factor `K` from [k_braced](#k_braced) or [k_sway](#k_sway) first when the column is part of a frame. Use [euler_stress](#euler_stress) when you know the slenderness and not the section. [torsional_load](#torsional_load) and the flexural-torsional functions take this load as their bending input.

### euler_stress

**In plain words:** Tells you the stress at which a column of a given slenderness starts to bend sideways. Use it when you know the slenderness and not the section.

**Result:** The critical stress, in the unit of `e`.

**It fails when:** `e` or `slenderness` is not finite or is 0 or less; or the result is too large.

**Uncertain form:** Call `euler_stress_u` (Rust, Go `EulerStressU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (e,slenderness > 0). The result has no seam, so a jump does not occur.

**Method:** Euler stress: pi squared times `e` over slenderness squared.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/euler.md#euler_stress`. Status: complete.

**More detail:** The Euler load divided by the area of the cross-section gives a stress. The area drops out when you use the slenderness, so the result depends only on the material and on how slim the column is. The formula is `sigma = pi^2 * e / slenderness^2`. A slimmer column gives a smaller stress. With `e` = 200 000 MPa and slenderness 100, the doc test gives 197.39 MPa.

**How it fits:** Use [euler_load](#euler_load) when you know the section. [euler_slenderness](#euler_slenderness) is the reverse. [secant_max_stress](#secant_max_stress) needs its average stress to stay below this stress, and [johnson_stress](#johnson_stress) uses it for slim columns.

### euler_slenderness

**In plain words:** Tells you how slim a column may be before a given stress makes it bend sideways. It is the reverse of `euler_stress`.

**Result:** The slenderness (no unit).

**It fails when:** `e` or `stress` is not finite or is 0 or less; or the result is too large.

**Uncertain form:** Call `euler_slenderness_u` (Rust, Go `EulerSlendernessU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (e,stress > 0). The result has no seam, so a jump does not occur.

**Method:** Solves the Euler stress formula for the slenderness.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/euler.md#euler_slenderness`. Status: complete.

**More detail:** Say that you pick a stress, for example the yield stress. This function tells you how slim a column must be before the Euler stress falls to that stress. The formula is `slenderness = pi * sqrt(e / stress)`. The code takes the two square roots one at a time, so `e / stress` cannot overflow. A doc test shows that [euler_stress](#euler_stress) of the result gives back the stress, within 1e-12.

**How it fits:** It is the reverse of [euler_stress](#euler_stress). [johnson_transition](#johnson_transition) is a close relative: it gives the slenderness where the Johnson parabola meets the Euler curve.

### euler_load_batch

**Sources:** same method as `euler_load`.

**In plain words:** Runs `euler_load` on each lane of three slices. Each lane has the same bits as the single call. Use it for many inputs at once.

**It fails when:** A slice has a length that differs from the others. Nothing is written then.

**Uncertain form:** None. This function takes plain numbers only.

**More detail:** You give three slices `e`, `i` and `l_eff` and one output slice. The function writes one `Result` for each lane. A lane that has a bad input gets its error in the output, and the other lanes still run. Each lane has the same bits as a call to [euler_load](#euler_load). With the feature `simd`, the code uses AVX2 on supported x86-64 processors, or NEON on ARM64. The slices must have the same length, or the call gives `BatchError::LengthMismatch` and writes nothing.

**How it fits:** Use it in place of a loop over [euler_load](#euler_load). Call [batch_kernel](#batch_kernel) to see which code runs.

### euler_stress_batch

**Sources:** same method as `euler_stress`.

**In plain words:** Runs `euler_stress` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.

**It fails when:** A slice has a length that differs from the others. Nothing is written then.

**Uncertain form:** None. This function takes plain numbers only.

**More detail:** You give two slices `e` and `slenderness` and one output slice. The function writes one `Result` for each lane. A lane that has a bad input gets its error in the output, and the other lanes still run. Each lane has the same bits as a call to [euler_stress](#euler_stress). With the feature `simd`, the code uses AVX2 on supported x86-64 processors, or NEON on ARM64. The slices must have the same length, or the call gives `BatchError::LengthMismatch` and writes nothing.

**How it fits:** Use it in place of a loop over [euler_stress](#euler_stress). Call [batch_kernel](#batch_kernel) to see which code runs.

### euler_slenderness_batch

**Sources:** same method as `euler_slenderness`.

**In plain words:** Runs `euler_slenderness` on each lane of two slices. Each lane has the same bits as the single call. Use it for many inputs at once.

**It fails when:** A slice has a length that differs from the others. Nothing is written then.

**Uncertain form:** None. This function takes plain numbers only.

**More detail:** You give two slices `e` and `stress` and one output slice. The function writes one `Result` for each lane. A lane that has a bad input gets its error in the output, and the other lanes still run. Each lane has the same bits as a call to [euler_slenderness](#euler_slenderness). With the feature `simd`, the code uses AVX2 on supported x86-64 processors, or NEON on ARM64. The slices must have the same length, or the call gives `BatchError::LengthMismatch` and writes nothing.

**How it fits:** Use it in place of a loop over [euler_slenderness](#euler_slenderness). Call [batch_kernel](#batch_kernel) to see which code runs.

### batch_kernel

**Sources:** none. Method: `docs/methods/batch.md#batch_kernel`. Status: complete.

**In plain words:** Tells you the name of the code that runs the batch functions: `scalar` or `avx2`.

**It fails when:** It does not fail.

**Uncertain form:** None. This function takes plain numbers only.

**More detail:** The answer is one of `"avx2"`, `"neon"` and `"scalar"`. The name `scalar` means plain code, one value at a time. Without the feature `simd`, the answer is always `scalar`. After [batch_force_scalar](#batch_force_scalar)`(true)`, the answer is also `scalar`.

**How it fits:** It tells you which code runs [euler_load_batch](#euler_load_batch), [euler_stress_batch](#euler_stress_batch) and [euler_slenderness_batch](#euler_slenderness_batch).

### batch_force_scalar

**Sources:** none. Method: `docs/methods/batch.md#batch_force_scalar`. Status: complete.

**In plain words:** Forces the scalar batch code for tests when `on` is true. When it is false, the processor selects the code. Without `simd`, this has no effect.

**It fails when:** It does not fail.

**Uncertain form:** None. This function takes plain numbers only.

**More detail:** This is a switch for tests. With `true`, the batch functions use the plain scalar code. With `false`, the processor selects the code again. Both kinds of code give the same bits, so a test can run a batch both ways and compare. Without the feature `simd`, it has no effect.

**How it fits:** Read the result of the switch with [batch_kernel](#batch_kernel). It changes how [euler_load_batch](#euler_load_batch) and its two partners run, not what they give.

## Column stress with load offset or yielding

### secant_max_stress

**In plain words:** Tells you the largest stress in a column when the load does not push exactly on the centre line. Use it to see how much a small offset adds to the stress.

**Result:** The largest stress, in the unit of `sigma`.

**It fails when:** `sigma` is below 0, or is at or above the Euler stress; `e` or `slenderness` is 0 or less; `ecc` is below 0; an input is not finite; or the result is too large.

**Uncertain form:** Call `secant_max_stress_u` (Rust, Go `SecantMaxStressU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (0 <= sigma < pi²e/slenderness²; e,slenderness > 0; ecc >= 0). The result has no seam, so a jump does not occur.

**Method:** The secant formula of a column with pinned ends and an offset load.

**Sources:** Timoshenko and Gere (1961) (not read); Young and Budynas (missing) (not read). Method: `docs/methods/secant.md#secant_max_stress`. Status: complete.

**More detail:** A push that misses the centre line of the column bends it from the first moment. The secant formula gives the largest compressive stress, which is at mid-length: `sigma_max = sigma * (1 + ecc * sec(u))`, with `u = (slenderness / 2) * sqrt(sigma / e)`. The [secant](https://en.wikipedia.org/wiki/Trigonometric_functions) `sec(u)` is 1 divided by `cos(u)`. Here `sigma` is the average stress (load over area). The number `ecc` has no unit: it is the eccentricity times the distance from the centre to the outer fibre, divided by the radius of gyration squared. With `ecc` = 0 the result is `sigma`. When `sigma` comes close to the Euler stress, the result grows very fast, and at the Euler stress the function gives an error. The model has pinned ends and the same offset at both ends.

**How it fits:** Get the upper limit of `sigma` from [euler_stress](#euler_stress). [secant_yield_stress](#secant_yield_stress) is the reverse: it finds the average stress that brings the largest stress to the yield stress.

### secant_yield_stress

**In plain words:** Tells you the average stress at which an offset column first starts to yield (the material starts to deform for good). It is the reverse of `secant_max_stress`.

**Result:** The average stress at first yield, in the unit of `yield_stress`.

**It fails when:** An input is not finite or is 0 or less; the search finds no answer; or the result is too large.

**Uncertain form:** Call `secant_yield_stress_u` (Rust, Go `SecantYieldStressU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (yield_stress > 0; e,slenderness > 0; ecc > 0). Near a seam of the formula (Minimum root bound at yield_stress=Euler stress (S0); No interior seam; the inverse endpoint fallback is S0. [source](../../src/secant.rs#L494)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** Searches by bisection for the stress at which the largest stress equals the yield stress.

**Sources:** Timoshenko and Gere (1961) (not read); Young and Budynas (missing) (not read). Method: `docs/methods/secant.md#secant_yield_stress`. Status: complete.

**More detail:** Engineers often want the average stress at which the most loaded fibre first reaches the yield stress. No closed formula gives it, so the code searches. It uses [bisection](https://en.wikipedia.org/wiki/Bisection_method) between 0 and the smaller of the yield stress and the Euler stress. With yield stress 250, `e` = 200 000, slenderness 100 and `ecc` = 0.25, the doc test shows that the answer is below both 250 and the Euler stress 197.39, and that [secant_max_stress](#secant_max_stress) of the answer gives 250 back, within 1e-12. The value `ecc` must be above 0, because with `ecc` = 0 the answer is simply the smaller of the yield stress and the Euler stress.

**How it fits:** It is the reverse of [secant_max_stress](#secant_max_stress). Compare the result with [johnson_stress](#johnson_stress) and [rankine_stress](#rankine_stress), which give a failure stress without an offset.

### johnson_transition

**In plain words:** Tells you the slenderness where two column rules meet. Below it the column fails by yielding. Above it the column bends sideways.

**Result:** The transition slenderness (no unit).

**It fails when:** `yield_stress` or `e` is not finite or is 0 or less; or the result is too large.

**Uncertain form:** Call `johnson_transition_u` (Rust, Go `JohnsonTransitionU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (yield_stress,e > 0). Near a seam of the formula (Finite/overflow fallback to reordered square roots (S0); threshold depends on float type. [source](../../src/johnson.rs#L499)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** Makes the parabola and the Euler curve meet with the same slope, and gives the slenderness at that point.

**Sources:** Johnson (missing) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/johnson.md#johnson_transition`. Status: complete.

**More detail:** Short columns yield before they bend sideways, and slim columns bend sideways before they yield. The Johnson parabola handles the short ones, and the Euler curve handles the slim ones. The two curves meet at one slenderness, `lambda_t = pi * sqrt(2 * e / yield_stress)`. There both give half the yield stress and have the same slope. For yield stress 250 and `e` = 200 000, in the same unit, the result is 125.66.

**How it fits:** Use it with [johnson_stress](#johnson_stress), which switches rule at this slenderness. [euler_slenderness](#euler_slenderness) is a close relative.

### johnson_stress

**In plain words:** Tells you the failure stress of a column of a given slenderness, for short and long columns with one rule. Use it when a column may yield before it bends.

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

**It fails when:** `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large.

**Uncertain form:** Call `johnson_stress_u` (Rust, Go `JohnsonStressU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (yield_stress,e > 0; slenderness >= 0). Near a seam of the formula (Parabola/Euler at lambda_t=pi sqrt(2e/yield_stress), J. [source](../../src/johnson.rs#L555)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** A parabola below the transition slenderness, and the Euler stress above it.

**Sources:** Johnson (missing) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/johnson.md#johnson_stress`. Status: complete.

**More detail:** This function gives one failure stress for columns of all lengths. Up to the transition slenderness it follows a parabola, `yield_stress * (1 - (slenderness / lambda_t)^2 / 2)`. Above it, the function gives the Euler stress. At slenderness 0 the result is the yield stress, and at the transition it is half of it. For yield stress 250, `e` = 200 000 and slenderness 80, the function gives 199.34. The library adds no safety factor.

![Failure stress against slenderness for yield stress 250 and modulus 200000: the Johnson parabola for short columns joins the Euler curve at slenderness 125.7.](../images/column-curves.svg)

**How it fits:** [johnson_transition](#johnson_transition) gives the switch point. [rankine_stress](#rankine_stress) is another rule. [euler_stress](#euler_stress) is the rule for slim columns alone.

### rankine_stress

**In plain words:** Tells you the failure stress of a column by a second rule. This rule blends yielding and sideways bending in one smooth curve.

**Result:** The stress, in the unit of `yield_stress`. A slenderness of 0 gives the yield stress.

**It fails when:** `yield_stress` or `e` is 0 or less; `slenderness` is below 0; an input is not finite; or the result is too large.

**Uncertain form:** Call `rankine_stress_u` (Rust, Go `RankineStressU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (yield_stress,e > 0; slenderness >= 0). The result has no seam, so a jump does not occur.

**Method:** Combines the yield stress and the Euler stress as the reverse of the sum of their reverses.

**Sources:** Johnson (missing) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/johnson.md#rankine_stress`. Status: complete.

**More detail:** The Rankine-Gordon formula blends the two limits in one smooth curve: `1 / sigma = 1 / yield_stress + 1 / euler_stress`. The result is always below both limits. A slenderness of 0 gives the yield stress. For yield stress 250, `e` = 200 000 and slenderness 100, the function gives 110.30, while the Euler stress is 197.39. The code writes it as `yield_stress / (1 + yield_stress / e * (slenderness / pi)^2)`.

**How it fits:** Use it in place of [johnson_stress](#johnson_stress) when you want one formula for all lengths with no switch point. [euler_stress](#euler_stress) gives its second limit.

## Frame columns (effective length)

### k_braced

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame cannot sway. Use the answer with `euler_load`.

**Result:** The effective length factor K (no unit).

**It fails when:** `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite.

**Uncertain form:** Call `k_braced_u` (Rust, Go `KBracedU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (ga,gb > 0). The result has no seam, so a jump does not occur.

**Method:** Solves the alignment chart equation for a frame that cannot sway, by a root search.

**Sources:** Julian and Lawrence (1959) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/alignment.md#k_braced`. Status: complete.

**More detail:** In a frame, the ends of a column are not pinned. The beams that join the column hold it, more or less. The effective length factor `K` tells how long an equal pinned column would be, as a share of the real length. A braced frame cannot sway, so `K` is between 1/2 and 1. The inputs `ga` and `gb` describe the ends: each is the stiffness `E I / L` of the columns divided by that of the beams at that joint. A fixed end is the limit of a small `ga`, and a pinned end is the limit of a large one. You give a small or large finite number, and the tests use values from 1e-6 to 1e6. The code solves the equation of the alignment chart with [bisection](https://en.wikipedia.org/wiki/Bisection_method). For `ga` = `gb` = 1, the result is 0.774.

**How it fits:** Multiply the result by the real length of the column, and pass that to `l_eff` of [euler_load](#euler_load). If the frame can sway, use [k_sway](#k_sway).

### k_sway

**In plain words:** Tells you how long a column behaves, as a share of its real length, when the frame can sway. The answer is more than 1.

**Result:** The effective length factor K (no unit), above 1.

**It fails when:** `ga` or `gb` is not finite or is 0 or less; the search finds no answer; or the result is not finite.

**Uncertain form:** Call `k_sway_u` (Rust, Go `KSwayU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (ga,gb > 0). Near a seam of the formula (sin(x)/x limit at search endpoint x=0; no interior seam. [source](../../src/alignment.rs#L569)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** Solves the alignment chart equation for a frame that can sway, by a root search.

**Sources:** Julian and Lawrence (1959) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/alignment.md#k_sway`. Status: complete.

**More detail:** In a frame that can sway, the top of the column moves sideways when it buckles. The column then behaves as if it were longer than it is, so `K` is above 1. The inputs `ga` and `gb` have the same meaning as for [k_braced](#k_braced), and the same limits for fixed and pinned ends. The code solves the sway equation of the alignment chart by [bisection](https://en.wikipedia.org/wiki/Bisection_method). For `ga` = `gb` = 1, the result is 1.317.

**How it fits:** Multiply the result by the real length, and pass that to `l_eff` of [euler_load](#euler_load). For a frame that cannot sway, use [k_braced](#k_braced).

## Twisting, and bending with twisting

### torsional_load

**In plain words:** Tells you the force at which a thin open section, such as an angle or a channel, starts to twist along its length.

**Result:** The force at which twisting starts.

**It fails when:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large.

**Uncertain form:** Call `torsional_load_u` (Rust, Go `TorsionalLoadU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (e,g,j,l_z,r0 > 0; cw >= 0). The result has no seam, so a jump does not occur.

**Method:** Adds the twist stiffness of the section and its warping stiffness, then divides by the polar radius squared.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/torsional.md#torsional_load`. Status: complete.

**More detail:** A thin open section, such as an angle or a channel, can twist about its shear centre instead of bending. Two things resist the twist: the St. Venant [torsion constant](https://en.wikipedia.org/wiki/Torsion_constant) `j`, and the warping constant `cw`. The formula is `P = (g * j + pi^2 * e * cw / l_z^2) / r0^2`, where `l_z` is the effective length for twisting and `r0` is the polar radius about the shear centre. The warping constant may be 0. With `e` = 160 000, `g` = 80 000, `j` = 2, `cw` = 0, `l_z` = 3000 and `r0` = 4, the doc test gives 10 000 N.

**How it fits:** Use the result as `pz` in [flexural_torsional_symmetric](#flexural_torsional_symmetric) or [flexural_torsional_load](#flexural_torsional_load). Get the bending loads from [euler_load](#euler_load).

### flexural_torsional_symmetric

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has one line of symmetry.

**Result:** The smaller force at which bending and twisting buckle together.

**It fails when:** `py`, `pz` or `h` is 0 or less; `h` is above 1; an input is not finite; or the result is too large.

**Uncertain form:** Call `flexural_torsional_symmetric_u` (Rust, Go `FlexuralTorsionalSymmetricU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (py,pz > 0; 0 < h <= 1). Near a seam of the formula (At h=1 result=min(py,pz); repeated-root seam R at py=pz. [source](../../src/torsional.rs#L306)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** Solves a quadratic equation and takes the smaller root.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/torsional.md#flexural_torsional_symmetric`. Status: complete.

**More detail:** When the shear centre and the centroid are apart, bending and twisting couple. The column then buckles at a load at or below both the bending load `py` and the twisting load `pz`. The number `h` is `1 - y0^2 / r0^2`: it is 1 when there is no offset, and smaller when the offset is larger. The load is the smaller root of the quadratic equation `h * P^2 - (py + pz) * P + py * pz = 0`. With `py` = `pz` = 5 and `h` = 1, the doc test gives 5.

**How it fits:** Get `py` from [euler_load](#euler_load) and `pz` from [torsional_load](#torsional_load). For a section with no axis of symmetry, use [flexural_torsional_load](#flexural_torsional_load).

### flexural_torsional_load

**In plain words:** Tells you the buckling force of a column that bends and twists together, when the section has no line of symmetry.

**Result:** The smallest force at which bending and twisting buckle together.

**It fails when:** A force or `r0` is 0 or less; an offset is not finite; the offsets are too large for `r0`; the root search fails; or the result is too large.

**Uncertain form:** Call `flexural_torsional_load_u` (Rust, Go `FlexuralTorsionalLoadU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (px,py,pz,r0 > 0; x0,y0 real; x0²+y0² < r0²). Near a seam of the formula (Scaling minimum changes when two loads match (S0); decoupled lowest eigenvalue crossings R. [source](../../src/torsional.rs#L453)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** Finds the lowest root of the coupled cubic equation by a root search.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/torsional.md#flexural_torsional_load`. Status: complete.

**More detail:** A section with no axis of symmetry couples bending about both axes with twisting. Its buckling load is the smallest root of a cubic equation in `P` that contains `px`, `py`, `pz`, the offsets `x0` and `y0` of the shear centre, and the polar radius `r0`. The code scales the equation by the smallest of the three loads and finds the root on [0, 1] by [bisection](https://en.wikipedia.org/wiki/Bisection_method). The offsets must be smaller than `r0`, as `(x0 / r0)^2 + (y0 / r0)^2` must be below 1. With zero offsets the answer is the smallest of `px`, `py` and `pz`; the doc test gives 3 for 3, 5 and 4.

**How it fits:** Get `px` and `py` from [euler_load](#euler_load) and `pz` from [torsional_load](#torsional_load). With one axis of symmetry, [flexural_torsional_symmetric](#flexural_torsional_symmetric) is simpler.

## Beam sideways buckling

### ltb_moment

**In plain words:** Tells you the bending moment at which a deep, narrow beam twists and falls sideways. You need it when a beam has no side support along its span.

**Result:** The critical moment (force times length).

**It fails when:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large.

**Uncertain form:** Call `ltb_moment_u` (Rust, Go `LtbMomentU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (e,g,iy,j,l,k,kw > 0; cw >= 0). The result has no seam, so a jump does not occur.

**Method:** The elastic formula for a beam with equal end moments, with one term for twisting and one for warping.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/ltb.md#ltb_moment`. Status: complete.

**More detail:** A deep, narrow beam that bends about its strong axis can suddenly bend sideways and twist. This is [lateral-torsional buckling](https://en.wikipedia.org/wiki/Buckling). The function gives the moment at which it starts, for a beam with a doubly symmetric section and a uniform moment between its lateral supports: `M = (pi / (k * l)) * sqrt(e * iy * (g * j + pi^2 * e * cw / (kw * l)^2))`. The span `l` is the distance between side supports. The factors `k` and `kw` are effective length factors for sideways bending and for warping. The warping constant `cw` may be 0. The result is a force times a length.

**How it fits:** [ltb_length](#ltb_length) is the reverse for `k` = `kw` = 1. [torsional_load](#torsional_load) uses the same `g * j` and warping terms for a column.

### ltb_length

**In plain words:** Tells you how long a beam may span between side supports before a given moment makes it fall sideways. It is the reverse of `ltb_moment` with both factors at 1.

**Result:** The span (length).

**It fails when:** `cw` is below 0; any other input is 0 or less; an input is not finite; or the result is too large.

**Uncertain form:** Call `ltb_length_u` (Rust, Go `LtbLengthU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (e,g,iy,j,m > 0; cw >= 0). The result has no seam, so a jump does not occur.

**Method:** Solves the critical moment formula for the span.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/ltb.md#ltb_length`. Status: complete.

**More detail:** Say that the moment on the beam is fixed. This function gives the longest span between side supports for which the beam just starts to fall sideways. It solves the formula of [ltb_moment](#ltb_moment), with `k` = `kw` = 1, for the span. The equation is a quadratic in `pi^2 / l^2`, and the code uses a stable form of its root. A doc test shows that the span that [ltb_moment](#ltb_moment) gets from 3000 comes back as 3000, within 1e-9.

**How it fits:** It is the reverse of [ltb_moment](#ltb_moment). A beam with a longer span than the result buckles sideways at the given moment.

## Plate buckling

### plate_k_compression

**In plain words:** Tells you the buckling coefficient of a flat rectangular plate that is pushed along its length. Use it before `plate_critical_stress`.

**Result:** Two numbers: the coefficient `k` (no unit), and the number of half waves `m` of the buckled shape (as a float).

**It fails when:** `alpha` is not finite or is 0 or less; or `k` is too large.

**Uncertain form:** Call `plate_k_compression_u` (Rust, Go `PlateKCompressionU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (alpha > 0). Near a seam of the formula (floor(alpha), max(1) candidate switches S0; mode crossings P. [source](../../src/plate.rs#L574)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** Takes the lowest coefficient over the whole numbers of half waves, for a plate with simply supported edges.

**Sources:** Timoshenko and Woinowsky-Krieger (missing) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/plate.md#plate_k_compression`. Status: complete.

**More detail:** A thin flat plate pushed along its length buckles into half waves. The coefficient `k` says how many times the stress is larger than a basic value. The plate has length `a` and width `b`, with aspect ratio `alpha = a / b`. The plate buckles in `m` half waves along its length, and the formula is `k = (m / alpha + alpha / m)^2`. The code tests the whole numbers `m0 = max(1, floor(alpha))` and `m0 + 1`, and keeps the one with the smaller `k`. The value of `k` is never below 4, and it is exactly 4 when `alpha` is a whole number. For a square plate, the doc test gives `k` = 4 with one half wave. For `alpha` = 1.5, the function gives `k` = 4.34 with two half waves. All four edges are simply supported.

![Buckling coefficient k of a simply supported plate against the aspect ratio. The curve touches k = 4 at whole numbers of alpha.](../images/plate-coefficient.svg)

**How it fits:** Pass `k` to [plate_critical_stress](#plate_critical_stress). When a stress also acts across the width, use [plate_k_biaxial](#plate_k_biaxial).

### plate_k_biaxial

**In plain words:** Tells you the buckling coefficient of a flat plate that is pushed along its length and also pushed or pulled across its width.

**Result:** Two numbers: the coefficient `k`, and the number of half waves `m` (as a float).

**It fails when:** `alpha` is 0 or less; `phi` is above 2; an input is not finite; or `k` is too large.

**Uncertain form:** Call `plate_k_biaxial_u` (Rust, Go `PlateKBiaxialU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (alpha > 0; phi <= 2; at least one candidate has (m/alpha)²+phi > 0). Near a seam of the formula (max(1-2phi,0) at phi=0.5 and floor of its scaled root (S0); invalid candidate denominator at zero; selected mode crossings B. [source](../../src/plate.rs#L673)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** Takes the lowest coefficient over the whole numbers of half waves, with the cross stress added.

**Sources:** Timoshenko and Woinowsky-Krieger (missing) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/plate.md#plate_k_biaxial`. Status: complete.

**More detail:** This is the same problem as in [plate_k_compression](#plate_k_compression), with a second stress across the width. The ratio `phi` is the cross stress divided by the stress along the length. A negative `phi` means cross tension, and `phi` = 0 gives the same answer as [plate_k_compression](#plate_k_compression). The formula is `k = (mu + 1)^2 / (mu + phi)` with `mu = (m / alpha)^2`. The code tests two neighbouring whole numbers `m`, and keeps the one with the smaller `k`. The model has one half wave across the width, which is the lowest case when `phi` is at most 2.

**How it fits:** Pass `k` to [plate_critical_stress](#plate_critical_stress). With `phi` = 0, use [plate_k_compression](#plate_k_compression).

### plate_critical_stress

**In plain words:** Tells you the stress at which a flat plate starts to buckle, when you know its coefficient, material, thickness and width.

**Result:** The critical stress, in the unit of `e`.

**It fails when:** `k`, `e`, `t` or `b` is 0 or less; `nu` is outside its range; an input is not finite; or the result is too large.

**Uncertain form:** Call `plate_critical_stress_u` (Rust, Go `PlateCriticalStressU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (k,e,t,b > 0; -1 < nu <= 0.5). The result has no seam, so a jump does not occur.

**Method:** The classic plate buckling formula: `k` times a stiffness term times thickness over width, squared.

**Sources:** Timoshenko and Woinowsky-Krieger (missing) (not read); Timoshenko and Gere (1961) (not read). Method: `docs/methods/plate.md#plate_critical_stress`. Status: complete.

**More detail:** The stress along the length at which the plate buckles is `sigma = k * pi^2 * e / (12 * (1 - nu^2)) * (t / b)^2`. The thickness `t` and the width `b` matter most: a thin, wide plate buckles at a low stress. [Poisson's ratio](https://en.wikipedia.org/wiki/Poisson%27s_ratio) `nu` must be above -1 and at most 0.5. With `k` = 4, `e` = 200 000 MPa, `nu` = 0.3, `t` = 2 mm and `b` = 200 mm, the function gives 72.30 MPa.

**How it fits:** Get `k` from [plate_k_compression](#plate_k_compression) or [plate_k_biaxial](#plate_k_biaxial) first.

## Beam-columns (bending and compression together)

### amplification_uniform_load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when the sideways load is spread along the column.

**Result:** The factor by which the bending grows (no unit).

**It fails when:** `p` is below 0, is 1 or more, or is not finite; or the result is too large.

**Uncertain form:** Call `amplification_uniform_load_u` (Rust, Go `AmplificationUniformLoadU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (0 <= p < 1). Near a seam of the formula (p=0 removable limit Z; no interior seam. [source](../../src/beamcolumn.rs#L713)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** A closed formula from the beam-column equation for pinned ends.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/beamcolumn.md#amplification_uniform_load`. Status: complete.

**More detail:** A member that carries a sideways load and a push along its length bends more than the sideways load alone would make it bend. The push acts on the bent shape and adds to the bending. This function gives the ratio of the bending moment with the push to that without it, for a uniform sideways load along the member. Write `p = P / Pe`, the push over the Euler load of the pinned member, and `u = (pi / 2) * sqrt(p)`. The ratio is `2 * (sec(u) - 1) / u^2`. At `p` = 0 it is 1, and it grows without limit as `p` goes to 1. For `p` = 0.5 the function gives 2.030. The model has pinned ends.

**How it fits:** Get `Pe` from [euler_load](#euler_load) and divide the axial force by it. For the other load patterns use [amplification_point_load](#amplification_point_load) and [amplification_end_moments](#amplification_end_moments).

### amplification_point_load

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when one sideways load acts at mid-span.

**Result:** The factor by which the bending grows (no unit).

**It fails when:** `p` is below 0, is 1 or more, or is not finite; or the result is too large.

**Uncertain form:** Call `amplification_point_load_u` (Rust, Go `AmplificationPointLoadU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (0 <= p < 1). Near a seam of the formula (p=0 removable limit Z; no interior seam. [source](../../src/beamcolumn.rs#L782)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** A closed formula from the beam-column equation for pinned ends.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/beamcolumn.md#amplification_point_load`. Status: complete.

**More detail:** A member that carries a sideways load and a push along its length bends more than the sideways load alone would make it bend. The push acts on the bent shape and adds to the bending. This function gives the ratio of the bending moment with the push to that without it, for one sideways load at mid-span. Write `p = P / Pe`, the push over the Euler load of the pinned member, and `u = (pi / 2) * sqrt(p)`. The ratio is `tan(u) / u`. At `p` = 0 it is 1, and it grows without limit as `p` goes to 1. For `p` = 0.5 the function gives 1.817. The model has pinned ends.

**How it fits:** Get `Pe` from [euler_load](#euler_load) and divide the axial force by it. For the other load patterns use [amplification_uniform_load](#amplification_uniform_load) and [amplification_end_moments](#amplification_end_moments).

### amplification_end_moments

**In plain words:** Tells you by how much a compression force makes the bending of a column grow, when moments act at the two ends.

**Result:** The factor by which the bending grows (no unit).

**It fails when:** `p` is below 0, is 1 or more, or is not finite; `beta` is outside -1 to 1 or not finite; or the result is too large.

**Uncertain form:** Call `amplification_end_moments_u` (Rust, Go `AmplificationEndMomentsU`, same name in Python, Java and the other languages that have it) with one measured number (value, std_dev) for each input, in the order of the plain call. A warning near_limit names the input when the nominal value plus or minus 2 standard deviations leaves the limit (0 <= p < 1; -1 <= beta <= 1). Near a seam of the formula (beta=cos(pi sqrt(p)) maximum switch E; p=0 endpoint. [source](../../src/beamcolumn.rs#L657)) the result carries the near_limit warning when the step is small (a corner), and the output is unavailable, with the reason, when the step is large (a jump).

**Method:** A closed formula from the beam-column equation for pinned ends.

**Sources:** Timoshenko and Gere (1961) (not read). Method: `docs/methods/beamcolumn.md#amplification_end_moments`. Status: complete.

**More detail:** Here the sideways effect comes from moments at the two ends of the member. The ratio `beta = M_A / M_B` of the two end moments is between -1 and 1, and `M_B` is the larger one. When the largest moment lies inside the span, the ratio is `sqrt(beta^2 - 2 * beta * cos(2u) + 1) / sin(2u)`, with `u = (pi / 2) * sqrt(p)` and `p = P / Pe`. Otherwise the largest moment stays at an end, and the ratio is 1. At `p` = 0 it is 1 (doc test). For `p` = 0.5 and `beta` = 1 (equal moments, single curvature), the function gives 2.252.

**How it fits:** Get `Pe` from [euler_load](#euler_load). For a load along the member, use [amplification_uniform_load](#amplification_uniform_load) or [amplification_point_load](#amplification_point_load).



## Uncertainty in Rust

The Euler functions also accept measured inputs. For example, the calls are:

```rust
use ricemath_stability::{euler_load, euler::euler_load_u, uncertain::Measured};
let plain = euler_load(200_000.0_f64, 8.0, 4.0)?;
let measured = euler_load_u(Measured::new(200_000.0_f64, 100.0)?,
    Measured::exact(8.0), Measured::new(4.0, 0.01)?)?;
# Ok::<(), Box<dyn std::error::Error>>(())
```

Each result retains the plain value and adds a standard deviation in the same units.
An interval of two standard deviations reaching an input limit gives `NearLimit`,
with the input name. A nominal value outside its range still gives the plain error.
`Measured::exact` gives zero input uncertainty. The `Measured`, `Warning`, `WarningKind`, `Uncertain`, `Unavailable` and `Field` types are shared by the ricemath libraries (they come from `ricemath_core::measured`, and `ricemath_stability::uncertain` exports them again), so a measured value goes from one ricemath library to another with no conversion. `Measured::new` gives the shared error type; the error of this library has `From` for it. Standard deviations must be finite
and nonnegative. Inputs are independent unless a `_propagate` call supplies a
symmetric positive semidefinite correlation matrix with diagonal one.

| Plain function | Uncertain form | Warnings and unavailable outputs |
|---|---|---|
| `euler_load` | `euler::euler_load_u` | Warns when `e`, `i`, or `l_eff` reaches zero within two standard deviations; no interior seam. |
| `euler_stress` | `euler::euler_stress_u` | Warns when `e` or `slenderness` reaches zero; no interior seam. |
| `euler_slenderness` | `euler::euler_slenderness_u` | Warns when `e` or `stress` reaches zero; no interior seam. |
| `stepped_column_factor` | `euler::stepped_column_factor_u` | Warns at each positive input limit. Changing the root bracket bound is smooth. |
| `euler_load_foundation` | `euler::euler_load_foundation_u` | Warns at input limits. Near a mode crossing, `load` uses the larger full-side uncertainty and warns; `mode` is unavailable with a reason. |
| `ltb_moment` | `ltb::ltb_moment_u` | Warns when an input reaches zero within two standard deviations (`cw` at its limit 0); no seam. |
| `ltb_length` | `ltb::ltb_length_u` | Warns at the same limits; no seam. |
| `ltb_moment_monosymmetric` | `ltb::ltb_moment_monosymmetric_u` | Warns at the same limits; `beta_x` has no limit and the sign switch of the formula is smooth. |
| `torsional_load` | `torsional::torsional_load_u` | Warns when an input reaches zero (`cw` at its limit 0); no seam. |
| `plate_critical_stress` | `plate::plate_critical_stress_u` | Warns when `k`, `e`, `t` or `b` reaches zero, or `nu` reaches -1 or 0.5; no seam. |
| `tangent_modulus_stress` | `johnson::tangent_modulus_stress_u` | Warns when `e`, `sigma_02` or `slenderness` reaches zero, or `n` reaches 1; the root is smooth (implicit derivative), no seam. |
| `plate_k_compression` | `plate::plate_k_compression_u` | Warns when `alpha` reaches zero. At a mode crossing `k` has a corner (warning, larger one-sided standard deviation) and `m` jumps, so `m` is unavailable with a reason. |
| `plate_k_biaxial` | `plate::plate_k_biaxial_u` | Same mode crossings as compression; also warns when `phi` reaches 2. |
| `plate_k_compression_clamped` | `plate::plate_k_compression_clamped_u` | Same mode crossings; the slope of each mode is the implicit derivative of its eigen-equation. |
| `plate_k_compression_free_edge` | `plate::plate_k_compression_free_edge_u` | Warns when `alpha` reaches zero, or `nu` leaves 0 to 0.5; the root is smooth, no seam. |
| `flexural_torsional_symmetric` | `torsional::flexural_torsional_symmetric_u` | Warns when `py`, `pz` reaches zero or `h` reaches 1. At `h = 1` the result is `min(py, pz)`: a corner at `py = pz`; the slope in `h` is infinite there, so the result is unavailable when `h` has a standard deviation. |
| `flexural_torsional_load` | `torsional::flexural_torsional_load_u` | Warns when `px`, `py`, `pz` or `r0` reaches zero, or `(x0^2 + y0^2)/r0^2` reaches 1. With `x0 = y0 = 0` the result is the smallest load: a corner at ties. |

Each form also has a `_propagate` form taking value and standard-deviation arrays
in plain argument order, plus optional correlations, and returning the full gradient.
The five Euler forms are available in Rust. Secant and alignment uncertainty forms
are pending. Plain functions and their use are unchanged.

## Uncertainty in Ada

In Ada, `Euler_Load`, `Euler_Stress` and `Euler_Slenderness` also accept one measured number `(Value, Std_Dev)` for each input:

```ada
Plain     : constant Euler.Result := Euler.Euler_Load (200_000.0, 8.0, 4.0);
Uncertain : constant Euler.U.Output :=
  Euler.Euler_Load ((200_000.0, 20.0), (8.0, 0.0008), (4.0, 0.0004));
```

The output has the plain value, a standard deviation, the gradient and a note. `Euler.U.Image` shows `near_limit: <input>`
when two standard deviations reach an input limit. The other Ada functions follow later. Plain calls do not change.


## Uncertainty in Fortran

The Fortran page is [fortran/README.md](https://github.com/ricemath/ricemath-stability/blob/main/fortran/README.md).

Every function that has a `_propagate` form in the C library takes `type(measured)` inputs in the module
`ricemath_stability_uncertain`, under the plain name. A function with two outputs gives two `type(measured_result)`
values. The plain calls do not change.

## Uncertainty in MATLAB and Octave

The page is [docs/matlab.md](https://github.com/ricemath/ricemath-stability/blob/main/docs/matlab.md).

Every function on that page has a plain call and takes measured inputs: pass a scalar struct with the fields `value`
and `std_dev` in place of a number. The wrappers exist for every function of the C header, including
`stepped_column_factor`, `tangent_modulus`, `euler_load_foundation` and the `deflection_amplification_*` functions.

## Uncertainty in COBOL

The COBOL page is [cobol/README.md](https://github.com/ricemath/ricemath-stability/blob/main/cobol/README.md).

Plain calls do not change. The COBOL calls with the ending `-U` take one measured number for each input, a value and a standard deviation, in the order of the plain function. Copy `ricemath-stability-uncertain.cpy` and `ricemath-stability-result.cpy` from `cobol/copy/`, and link `cobol/src/uncertain.cob`. Here are the plain call and the uncertain call side by side:

```cobol
*> Plain call: the Euler load of a column.
CALL "rm_stability_euler_load" USING BY VALUE E I L-EFF
    BY REFERENCE OUT RM-DETAIL RETURNING RM-CODE
END-CALL
*> Uncertain call: the same inputs, each with a standard deviation (0 is exact).
CALL "RM-EULER-LOAD-U" USING RM-U-VALUE(1) RM-U-STD-DEV(1) OMITTED
    RM-U-OUT(1) RM-U-OUT-SD(1) RM-U-NOTE(1) RM-U-GRADIENT(1)
    RM-DETAIL RM-CODE
END-CALL
```

`RM-U-OUT` has the same value as the plain call. `RM-U-OUT-SD` is its standard deviation. `RM-U-GRADIENT` has the partial derivatives. Put a correlation matrix in `RM-U-CORR` by rows and pass it in the place of `OMITTED`.

To read the note, call `RM-STABILITY-NOTE-TEXT` with the entry name, the note and a text field. A note of 0 gives an empty text. The text `near_limit: e` means that an input, here `e`, is within two standard deviations of its limit; the result is complete and the status is 0. The text `unavailable: <reason>` means that this output has no sure standard deviation; the other outputs are normal. The example `cobol/example/uncertain.cob` shows it; run it with `bash cobol/run.sh uncertain-example`.

## Uncertainty in Java

In Java, every in-scope method of `Stability` also takes one `Measured` number `(value, stdDev)` for each input, in the order of the plain method. The plain call and the uncertain call stand side by side:

```java
double plain = Stability.eulerLoad(200000.0, 8.0, 4.0);
UncertainResult uncertain = Stability.eulerLoad(
    new Measured(200000.0, 20.0), new Measured(8.0, 0.0008), new Measured(4.0, 0.0004));
```

`uncertain.value()` has the same bits as `plain`. `uncertain.stdDev()` is the standard deviation of the output and `uncertain.gradient()` holds the partial derivatives in the order of the inputs. `uncertain.warnings()` holds `near_limit: input <n>` when two standard deviations reach an input limit or a corner; the call then still gives the result. A point where the C function gives an error raises `StabilityException`, which names the reason and the input. Plain calls do not change.


---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-stability/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->

