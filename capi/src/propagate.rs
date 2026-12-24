//! Uncertainty propagation exports: `*_propagate` (f64) and `*_propagate_f32`.
//!
//! Each export takes flattened inputs in plain parameter order, an optional row-major correlation
//! matrix and an optional output-by-input gradient. Results are written only after every check and
//! the core call succeed, so a failure leaves all result buffers unchanged.
use super::{
    Fault, RM_STABILITY_INVALID_INPUT, RM_STABILITY_NULL_POINTER, RM_STABILITY_PANIC,
    RmStabilityErrorDetail, fault_of, finish, run,
};
use core::array::from_fn;
use ricemath_stability::euler::FoundationPropagated;
use ricemath_stability::uncertain::{
    Field, Measured, Propagated, Uncertain, UncertainError, Unavailable, Warning,
};
use ricemath_stability::{
    Float, alignment, beamcolumn, euler, johnson, ltb, plate, secant, torsional,
};

/// Every output of the call lost its uncertainty at a jump across a seam.
pub const RM_STABILITY_JUMP: i32 = 7;
const NOTE_NEAR_LIMIT: i32 = 1;
const NOTE_UNAVAILABLE: i32 = 2;

/// One output of a call: a full result, a result without a gradient, or a lost output.
enum Slot<T, const N: usize> {
    Full(Propagated<T, N>),
    Value(Uncertain<T>),
    Lost,
}

type Slots<T, const N: usize, const M: usize> = Result<[Slot<T, N>; M], UncertainError>;

fn one<T, const N: usize>(r: Result<Propagated<T, N>, UncertainError>) -> Slots<T, N, 1> {
    r.map(|p| [Slot::Full(p)])
}

fn slot<T, const N: usize>(r: Result<Propagated<T, N>, Unavailable>) -> Slot<T, N> {
    r.map_or(Slot::Lost, Slot::Full)
}

fn found<T>(r: Result<FoundationPropagated<T>, UncertainError>) -> Slots<T, 4, 2> {
    r.map(|f| [slot(f.load), slot(f.mode)])
}

/// A pair keeps each available output when the core reports only a lost output: the plain
/// `_u` call then gives the value and deviation, and the gradient of that output is NaN.
fn pair<T, const N: usize>(
    r: Result<[Propagated<T, N>; 2], UncertainError>,
    fields: impl FnOnce() -> Result<[Field<T>; 2], UncertainError>,
) -> Slots<T, N, 2> {
    match r {
        Ok([a, b]) => Ok([Slot::Full(a), Slot::Full(b)]),
        Err(UncertainError::Unavailable(_)) => {
            let keep = |f: Field<T>| f.map_or(Slot::Lost, Slot::Value);
            let [a, b] = fields()?;
            Ok([keep(a), keep(b)])
        }
        Err(e) => Err(e),
    }
}

fn measured<T: Float, const N: usize>(v: [T; N], d: [T; N]) -> [Measured<T>; N] {
    from_fn(|i| {
        let x = v.get(i).copied().unwrap_or(T::ZERO);
        let u = d.get(i).copied().unwrap_or(T::ZERO);
        Measured::new(x, u).unwrap_or(Measured::exact(x))
    })
}

struct Ptrs<T> {
    value: *const T,
    std_dev: *const T,
    corr: *const T,
    out_value: *mut T,
    out_std_dev: *mut T,
    out_note: *mut i32,
    out_grad: *mut T,
}

fn null_fault(field: &'static str) -> Fault {
    Fault {
        code: RM_STABILITY_NULL_POINTER,
        field,
        reason: "the pointer is null",
        found: None,
    }
}

fn code_at(kind: i32, names: &[&str], input: &str) -> i32 {
    let pos = names
        .iter()
        .position(|n| *n == input)
        .and_then(|k| i32::try_from(k).ok());
    kind.saturating_add(pos.map_or(0, |k| 256_i32.saturating_mul(k.saturating_add(1))))
}

fn note_of(warning: Option<Warning>, names: &[&str]) -> i32 {
    warning.map_or(0, |w| code_at(NOTE_NEAR_LIMIT, names, w.input))
}

fn uncertain_fault(e: &UncertainError, names: &[&str]) -> Fault {
    match e {
        UncertainError::BadStdDev { input } => Fault {
            code: code_at(RM_STABILITY_INVALID_INPUT, names, input),
            field: "std_dev",
            reason: "std_dev is negative, infinite or NaN",
            found: None,
        },
        UncertainError::BadCorrelation { reason } => Fault {
            code: RM_STABILITY_INVALID_INPUT,
            field: "corr",
            reason,
            found: None,
        },
        UncertainError::Unavailable(u) => Fault {
            code: RM_STABILITY_JUMP,
            field: "",
            reason: u.reason,
            found: None,
        },
        UncertainError::Plain(p) => fault_of(p, names),
        _ => Fault {
            code: RM_STABILITY_JUMP,
            field: "",
            reason: "the uncertainty is not available",
            found: None,
        },
    }
}

fn drive<T: Float, const N: usize, const M: usize>(
    names: [&'static str; N],
    p: &Ptrs<T>,
    f: impl FnOnce([T; N], [T; N], Option<[[T; N]; N]>) -> Slots<T, N, M>,
) -> Result<(), Fault> {
    let required = [
        (p.value.is_null(), "value"),
        (p.std_dev.is_null(), "std_dev"),
        (p.out_value.is_null(), "out_value"),
        (p.out_std_dev.is_null(), "out_std_dev"),
        (p.out_note.is_null(), "out_note"),
    ];
    if let Some((_, field)) = required.iter().find(|(null, _)| *null) {
        return Err(null_fault(field));
    }
    // SAFETY: the pointer is non-null (checked above) and the caller promises `N` readable values.
    let at = |q: *const T, i: usize| unsafe { q.add(i).read() };
    let values: [T; N] = from_fn(|i| at(p.value, i));
    let devs: [T; N] = from_fn(|i| at(p.std_dev, i));
    let corr = if p.corr.is_null() {
        None
    } else {
        // SAFETY: `corr` is non-null and the caller promises `N * N` readable values.
        Some(from_fn(|i| from_fn(|j| at(p.corr, i * N + j))))
    };
    let slots = match run(|| Ok(f(values, devs, corr))) {
        None => {
            return Err(Fault {
                code: RM_STABILITY_PANIC,
                field: "",
                reason: "the library had an internal error",
                found: None,
            });
        }
        Some(Err(e)) => return Err(fault_of(&e, &names)),
        Some(Ok(Err(e))) => return Err(uncertain_fault(&e, &names)),
        Some(Ok(Ok(slots))) => slots,
    };
    if slots.iter().all(|s| matches!(s, Slot::Lost)) {
        return Err(uncertain_fault(
            &UncertainError::Unavailable(Unavailable {
                reason: "jump across a formula seam within two standard deviations",
            }),
            &names,
        ));
    }
    let nan = T::NAN;
    for (j, s) in slots.iter().enumerate() {
        let (v, u, note, g) = match s {
            Slot::Full(r) => (
                r.output.value,
                r.output.std_dev,
                note_of(r.output.warning, &names),
                r.gradient,
            ),
            Slot::Value(o) => (o.value, o.std_dev, note_of(o.warning, &names), [nan; N]),
            Slot::Lost => (nan, nan, NOTE_UNAVAILABLE, [nan; N]),
        };
        // SAFETY: the output pointers are non-null (checked above) and the caller promises `M`
        // writable values and notes; `out_grad` is checked for null and holds `M * N` values.
        unsafe {
            p.out_value.add(j).write(v);
            p.out_std_dev.add(j).write(u);
            p.out_note.add(j).write(note);
            if !p.out_grad.is_null() {
                for (k, x) in g.iter().enumerate() {
                    p.out_grad.add(j * N + k).write(*x);
                }
            }
        }
    }
    Ok(())
}

macro_rules! export {
    ($doc:literal, $name:ident, $t:ty, [$($a:ident),+], $n:literal, $m:literal, $adapt:expr) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// `value` and `std_dev` point to the inputs in plain order. `corr` is null (identity) or a
        /// row-major matrix. Each output has room for one value per output; `out_grad` is null or
        /// has room for one row of inputs per output. `detail` is null or valid for one write.
        /// No pointer overlaps another argument. The library does not check overlap.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $name(
            value: *const $t,
            std_dev: *const $t,
            corr: *const $t,
            out_value: *mut $t,
            out_std_dev: *mut $t,
            out_note: *mut i32,
            out_grad: *mut $t,
            detail: *mut RmStabilityErrorDetail,
        ) -> i32 {
            let ptrs = Ptrs { value, std_dev, corr, out_value, out_std_dev, out_note, out_grad };
            let result = drive::<$t, $n, $m>([$(stringify!($a)),+], &ptrs, $adapt);
            finish(result, detail)
        }
    };
}

macro_rules! prop {
    ($doc:literal, $n64:ident, $n32:ident, [$($a:ident),+], $n:literal, one, $cm:ident::$cf:ident) => {
        export!($doc, $n64, f64, [$($a),+], $n, 1, |v, d, c| one($cm::$cf::<f64>(v, d, c)));
        export!($doc, $n32, f32, [$($a),+], $n, 1, |v, d, c| one($cm::$cf::<f32>(v, d, c)));
    };
    ($doc:literal, $n64:ident, $n32:ident, [$($a:ident),+], $n:literal, found, $cm:ident::$cf:ident) => {
        export!($doc, $n64, f64, [$($a),+], $n, 2, |v, d, c| found($cm::$cf::<f64>(v, d, c)));
        export!($doc, $n32, f32, [$($a),+], $n, 2, |v, d, c| found($cm::$cf::<f32>(v, d, c)));
    };
    ($doc:literal, $n64:ident, $n32:ident, [$($a:ident),+], $n:literal, pair, $cm:ident::$cf:ident, $um:ident::$uf:ident, $f0:ident, $f1:ident) => {
        export!($doc, $n64, f64, [$($a),+], $n, 2, |v, d, c| pair($cm::$cf::<f64>(v, d, c), || {
            let [$($a),+] = measured(v, d);
            $um::$uf::<f64>($($a),+).map(|r| [r.$f0, r.$f1])
        }));
        export!($doc, $n32, f32, [$($a),+], $n, 2, |v, d, c| pair($cm::$cf::<f32>(v, d, c), || {
            let [$($a),+] = measured(v, d);
            $um::$uf::<f32>($($a),+).map(|r| [r.$f0, r.$f1])
        }));
    };
}

// GENERATED-LIST-BELOW
prop!("Propagate uncertainty through `rm_stability_k_braced`.", rm_stability_k_braced_propagate, rm_stability_k_braced_propagate_f32, [ga, gb], 2, one, alignment::k_braced_propagate);
prop!("Propagate uncertainty through `rm_stability_k_sway`.", rm_stability_k_sway_propagate, rm_stability_k_sway_propagate_f32, [ga, gb], 2, one, alignment::k_sway_propagate);
prop!("Propagate uncertainty through `rm_stability_g_for_k_braced`.", rm_stability_g_for_k_braced_propagate, rm_stability_g_for_k_braced_propagate_f32, [k, gb], 2, one, alignment::g_for_k_braced_propagate);
prop!("Propagate uncertainty through `rm_stability_g_for_k_sway`.", rm_stability_g_for_k_sway_propagate, rm_stability_g_for_k_sway_propagate_f32, [k, gb], 2, one, alignment::g_for_k_sway_propagate);
prop!("Propagate uncertainty through `rm_stability_stability_functions`.", rm_stability_stability_functions_propagate, rm_stability_stability_functions_propagate_f32, [p], 1, pair, alignment::stability_functions_propagate, alignment::stability_functions_u, first, second);
prop!("Propagate uncertainty through `rm_stability_amplification_end_moments`.", rm_stability_amplification_end_moments_propagate, rm_stability_amplification_end_moments_propagate_f32, [p, beta], 2, one, beamcolumn::amplification_end_moments_propagate);
prop!("Propagate uncertainty through `rm_stability_amplification_uniform_load`.", rm_stability_amplification_uniform_load_propagate, rm_stability_amplification_uniform_load_propagate_f32, [p], 1, one, beamcolumn::amplification_uniform_load_propagate);
prop!("Propagate uncertainty through `rm_stability_amplification_point_load`.", rm_stability_amplification_point_load_propagate, rm_stability_amplification_point_load_propagate_f32, [p], 1, one, beamcolumn::amplification_point_load_propagate);
prop!("Propagate uncertainty through `rm_stability_amplification_fixed_uniform_end`.", rm_stability_amplification_fixed_uniform_end_propagate, rm_stability_amplification_fixed_uniform_end_propagate_f32, [p], 1, one, beamcolumn::amplification_fixed_uniform_end_propagate);
prop!("Propagate uncertainty through `rm_stability_amplification_fixed_uniform_mid`.", rm_stability_amplification_fixed_uniform_mid_propagate, rm_stability_amplification_fixed_uniform_mid_propagate_f32, [p], 1, one, beamcolumn::amplification_fixed_uniform_mid_propagate);
prop!("Propagate uncertainty through `rm_stability_amplification_fixed_point_load`.", rm_stability_amplification_fixed_point_load_propagate, rm_stability_amplification_fixed_point_load_propagate_f32, [p], 1, one, beamcolumn::amplification_fixed_point_load_propagate);
prop!("Propagate uncertainty through `rm_stability_deflection_amplification_uniform_load`.", rm_stability_deflection_amplification_uniform_load_propagate, rm_stability_deflection_amplification_uniform_load_propagate_f32, [p], 1, one, beamcolumn::deflection_amplification_uniform_load_propagate);
prop!("Propagate uncertainty through `rm_stability_deflection_amplification_point_load`.", rm_stability_deflection_amplification_point_load_propagate, rm_stability_deflection_amplification_point_load_propagate_f32, [p], 1, one, beamcolumn::deflection_amplification_point_load_propagate);
prop!("Propagate uncertainty through `rm_stability_deflection_amplification_fixed_uniform_load`.", rm_stability_deflection_amplification_fixed_uniform_load_propagate, rm_stability_deflection_amplification_fixed_uniform_load_propagate_f32, [p], 1, one, beamcolumn::deflection_amplification_fixed_uniform_load_propagate);
prop!("Propagate uncertainty through `rm_stability_deflection_amplification_fixed_point_load`.", rm_stability_deflection_amplification_fixed_point_load_propagate, rm_stability_deflection_amplification_fixed_point_load_propagate_f32, [p], 1, one, beamcolumn::deflection_amplification_fixed_point_load_propagate);
prop!("Propagate uncertainty through `rm_stability_euler_load`.", rm_stability_euler_load_propagate, rm_stability_euler_load_propagate_f32, [e, i, l_eff], 3, one, euler::euler_load_propagate);
prop!("Propagate uncertainty through `rm_stability_euler_stress`.", rm_stability_euler_stress_propagate, rm_stability_euler_stress_propagate_f32, [e, slenderness], 2, one, euler::euler_stress_propagate);
prop!("Propagate uncertainty through `rm_stability_euler_slenderness`.", rm_stability_euler_slenderness_propagate, rm_stability_euler_slenderness_propagate_f32, [e, stress], 2, one, euler::euler_slenderness_propagate);
prop!("Propagate uncertainty through `rm_stability_stepped_column_factor`.", rm_stability_stepped_column_factor_propagate, rm_stability_stepped_column_factor_propagate_f32, [e, i1, l1, n1, i2, l2, n2], 7, one, euler::stepped_column_factor_propagate);
prop!("Propagate uncertainty through `rm_stability_euler_load_foundation`.", rm_stability_euler_load_foundation_propagate, rm_stability_euler_load_foundation_propagate_f32, [e, i, l, k_f], 4, found, euler::euler_load_foundation_propagate);
prop!("Propagate uncertainty through `rm_stability_johnson_transition`.", rm_stability_johnson_transition_propagate, rm_stability_johnson_transition_propagate_f32, [yield_stress, e], 2, one, johnson::johnson_transition_propagate);
prop!("Propagate uncertainty through `rm_stability_johnson_stress`.", rm_stability_johnson_stress_propagate, rm_stability_johnson_stress_propagate_f32, [yield_stress, e, slenderness], 3, one, johnson::johnson_stress_propagate);
prop!("Propagate uncertainty through `rm_stability_rankine_stress`.", rm_stability_rankine_stress_propagate, rm_stability_rankine_stress_propagate_f32, [yield_stress, e, slenderness], 3, one, johnson::rankine_stress_propagate);
prop!("Propagate uncertainty through `rm_stability_tangent_modulus`.", rm_stability_tangent_modulus_propagate, rm_stability_tangent_modulus_propagate_f32, [e, sigma_02, n, sigma], 4, one, johnson::tangent_modulus_propagate);
prop!("Propagate uncertainty through `rm_stability_tangent_modulus_stress`.", rm_stability_tangent_modulus_stress_propagate, rm_stability_tangent_modulus_stress_propagate_f32, [e, sigma_02, n, slenderness], 4, one, johnson::tangent_modulus_stress_propagate);
prop!("Propagate uncertainty through `rm_stability_ltb_moment`.", rm_stability_ltb_moment_propagate, rm_stability_ltb_moment_propagate_f32, [e, g, iy, j, cw, l, k, kw], 8, one, ltb::ltb_moment_propagate);
prop!("Propagate uncertainty through `rm_stability_ltb_length`.", rm_stability_ltb_length_propagate, rm_stability_ltb_length_propagate_f32, [e, g, iy, j, cw, m], 6, one, ltb::ltb_length_propagate);
prop!("Propagate uncertainty through `rm_stability_ltb_moment_monosymmetric`.", rm_stability_ltb_moment_monosymmetric_propagate, rm_stability_ltb_moment_monosymmetric_propagate_f32, [e, g, iy, j, cw, beta_x, l], 7, one, ltb::ltb_moment_monosymmetric_propagate);
prop!("Propagate uncertainty through `rm_stability_plate_k_compression`.", rm_stability_plate_k_compression_propagate, rm_stability_plate_k_compression_propagate_f32, [alpha], 1, pair, plate::plate_k_compression_propagate, plate::plate_k_compression_u, k, m);
prop!("Propagate uncertainty through `rm_stability_plate_k_biaxial`.", rm_stability_plate_k_biaxial_propagate, rm_stability_plate_k_biaxial_propagate_f32, [alpha, phi], 2, pair, plate::plate_k_biaxial_propagate, plate::plate_k_biaxial_u, k, m);
prop!("Propagate uncertainty through `rm_stability_plate_k_compression_clamped`.", rm_stability_plate_k_compression_clamped_propagate, rm_stability_plate_k_compression_clamped_propagate_f32, [alpha], 1, pair, plate::plate_k_compression_clamped_propagate, plate::plate_k_compression_clamped_u, k, m);
prop!("Propagate uncertainty through `rm_stability_plate_k_compression_free_edge`.", rm_stability_plate_k_compression_free_edge_propagate, rm_stability_plate_k_compression_free_edge_propagate_f32, [alpha, nu], 2, one, plate::plate_k_compression_free_edge_propagate);
prop!("Propagate uncertainty through `rm_stability_plate_critical_stress`.", rm_stability_plate_critical_stress_propagate, rm_stability_plate_critical_stress_propagate_f32, [k, e, nu, t, b], 5, one, plate::plate_critical_stress_propagate);
prop!("Propagate uncertainty through `rm_stability_secant_max_stress`.", rm_stability_secant_max_stress_propagate, rm_stability_secant_max_stress_propagate_f32, [sigma, e, slenderness, ecc], 4, one, secant::secant_max_stress_propagate);
prop!("Propagate uncertainty through `rm_stability_secant_yield_stress`.", rm_stability_secant_yield_stress_propagate, rm_stability_secant_yield_stress_propagate_f32, [yield_stress, e, slenderness, ecc], 4, one, secant::secant_yield_stress_propagate);
prop!("Propagate uncertainty through `rm_stability_secant_max_stress_unequal`.", rm_stability_secant_max_stress_unequal_propagate, rm_stability_secant_max_stress_unequal_propagate_f32, [sigma, e, slenderness, ecc_a, ecc_b], 5, one, secant::secant_max_stress_unequal_propagate);
prop!("Propagate uncertainty through `rm_stability_secant_yield_stress_unequal`.", rm_stability_secant_yield_stress_unequal_propagate, rm_stability_secant_yield_stress_unequal_propagate_f32, [yield_stress, e, slenderness, ecc_a, ecc_b], 5, one, secant::secant_yield_stress_unequal_propagate);
prop!("Propagate uncertainty through `rm_stability_flexural_torsional_symmetric`.", rm_stability_flexural_torsional_symmetric_propagate, rm_stability_flexural_torsional_symmetric_propagate_f32, [py, pz, h], 3, one, torsional::flexural_torsional_symmetric_propagate);
prop!("Propagate uncertainty through `rm_stability_flexural_torsional_load`.", rm_stability_flexural_torsional_load_propagate, rm_stability_flexural_torsional_load_propagate_f32, [px, py, pz, x0, y0, r0], 6, one, torsional::flexural_torsional_load_propagate);
prop!("Propagate uncertainty through `rm_stability_torsional_load`.", rm_stability_torsional_load_propagate, rm_stability_torsional_load_propagate_f32, [e, g, j, cw, l_z, r0], 6, one, torsional::torsional_load_propagate);
