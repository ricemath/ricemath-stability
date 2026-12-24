//! Measured exports: `*_u` (f64) and `*_f32_u`, one per plain call.
//!
//! Each export takes the plain inputs as measured values, in plain order, and writes one measured
//! output per plain output, then the error detail. It runs the matching propagate export with
//! local buffers and copies them to the caller only after status zero, so a failure leaves every
//! result unchanged.
use super::{RmStabilityErrorDetail, finish, propagate};

/// A measured input: a value and its standard deviation (zero means exact).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasured<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
}

/// A measured output: value, standard deviation and note (see the header).
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct RmMeasuredOut<T> {
    /// The nominal value.
    pub value: T,
    /// The standard deviation.
    pub std_dev: T,
    /// The note: 0, or kind plus 256 times the input position plus one.
    pub note: i32,
}

type Propagate<T> = unsafe extern "C" fn(
    *const T,
    *const T,
    *const T,
    *mut T,
    *mut T,
    *mut i32,
    *mut T,
    *mut RmStabilityErrorDetail,
) -> i32;

fn run_u<T: Copy, const N: usize, const M: usize>(
    inputs: [RmMeasured<T>; N],
    outs: [*mut RmMeasuredOut<T>; M],
    names: [&'static str; M],
    detail: *mut RmStabilityErrorDetail,
    call: Propagate<T>,
    zero: T,
) -> i32 {
    if let Some((_, name)) = outs.iter().zip(names).find(|(p, _)| p.is_null()) {
        return finish(Err(propagate::null_fault(name)), detail);
    }
    let values = inputs.map(|m| m.value);
    let devs = inputs.map(|m| m.std_dev);
    let mut v = [zero; M];
    let mut u = v;
    let mut notes = [0_i32; M];
    // SAFETY: every pointer is to a live local array of the length the export reads or writes; the
    // correlation and gradient pointers are null, which the export accepts.
    let status = unsafe {
        call(
            values.as_ptr(),
            devs.as_ptr(),
            core::ptr::null(),
            v.as_mut_ptr(),
            u.as_mut_ptr(),
            notes.as_mut_ptr(),
            core::ptr::null_mut(),
            detail,
        )
    };
    if status == 0 {
        for (((p, x), s), n) in outs.iter().zip(v).zip(u).zip(notes) {
            // SAFETY: the pointer was checked non-null; the caller promises it is aligned and writable.
            unsafe {
                p.write(RmMeasuredOut {
                    value: x,
                    std_dev: s,
                    note: n,
                });
            }
        }
    }
    status
}

macro_rules! measured {
    ($doc:literal, $n64:ident, $n32:ident, $p64:ident, $p32:ident, [$($a:ident),+], [$($o:ident),+]) => {
        measured!(@one $doc, $n64, f64, $p64, [$($a),+], [$($o),+]);
        measured!(@one $doc, $n32, f32, $p32, [$($a),+], [$($o),+]);
    };
    (@one $doc:literal, $n:ident, $t:ty, $p:ident, [$($a:ident),+], [$($o:ident),+]) => {
        #[doc = $doc]
        ///
        /// # Safety
        /// Each output pointer is aligned and writable for one value. `detail` is null, or aligned
        /// and valid for a write of one struct, and it does not overlap another argument.
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn $n(
            $($a: RmMeasured<$t>,)+ $($o: *mut RmMeasuredOut<$t>,)+
            detail: *mut RmStabilityErrorDetail,
        ) -> i32 {
            run_u([$($a),+], [$($o),+], [$(stringify!($o)),+], detail, propagate::$p, 0.0)
        }
    };
}

// GENERATED-LIST-BELOW
measured! {"Measured form of `rm_stability_k_braced`: measured inputs in plain order, measured outputs, then detail.", rm_stability_k_braced_u, rm_stability_k_braced_f32_u, rm_stability_k_braced_propagate, rm_stability_k_braced_propagate_f32, [ga, gb], [out]}
measured! {"Measured form of `rm_stability_k_sway`: measured inputs in plain order, measured outputs, then detail.", rm_stability_k_sway_u, rm_stability_k_sway_f32_u, rm_stability_k_sway_propagate, rm_stability_k_sway_propagate_f32, [ga, gb], [out]}
measured! {"Measured form of `rm_stability_g_for_k_braced`: measured inputs in plain order, measured outputs, then detail.", rm_stability_g_for_k_braced_u, rm_stability_g_for_k_braced_f32_u, rm_stability_g_for_k_braced_propagate, rm_stability_g_for_k_braced_propagate_f32, [k, gb], [out]}
measured! {"Measured form of `rm_stability_g_for_k_sway`: measured inputs in plain order, measured outputs, then detail.", rm_stability_g_for_k_sway_u, rm_stability_g_for_k_sway_f32_u, rm_stability_g_for_k_sway_propagate, rm_stability_g_for_k_sway_propagate_f32, [k, gb], [out]}
measured! {"Measured form of `rm_stability_stability_functions`: measured inputs in plain order, measured outputs, then detail.", rm_stability_stability_functions_u, rm_stability_stability_functions_f32_u, rm_stability_stability_functions_propagate, rm_stability_stability_functions_propagate_f32, [p], [out_k, out_m]}
measured! {"Measured form of `rm_stability_amplification_end_moments`: measured inputs in plain order, measured outputs, then detail.", rm_stability_amplification_end_moments_u, rm_stability_amplification_end_moments_f32_u, rm_stability_amplification_end_moments_propagate, rm_stability_amplification_end_moments_propagate_f32, [p, beta], [out]}
measured! {"Measured form of `rm_stability_amplification_uniform_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_amplification_uniform_load_u, rm_stability_amplification_uniform_load_f32_u, rm_stability_amplification_uniform_load_propagate, rm_stability_amplification_uniform_load_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_amplification_point_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_amplification_point_load_u, rm_stability_amplification_point_load_f32_u, rm_stability_amplification_point_load_propagate, rm_stability_amplification_point_load_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_amplification_fixed_uniform_end`: measured inputs in plain order, measured outputs, then detail.", rm_stability_amplification_fixed_uniform_end_u, rm_stability_amplification_fixed_uniform_end_f32_u, rm_stability_amplification_fixed_uniform_end_propagate, rm_stability_amplification_fixed_uniform_end_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_amplification_fixed_uniform_mid`: measured inputs in plain order, measured outputs, then detail.", rm_stability_amplification_fixed_uniform_mid_u, rm_stability_amplification_fixed_uniform_mid_f32_u, rm_stability_amplification_fixed_uniform_mid_propagate, rm_stability_amplification_fixed_uniform_mid_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_amplification_fixed_point_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_amplification_fixed_point_load_u, rm_stability_amplification_fixed_point_load_f32_u, rm_stability_amplification_fixed_point_load_propagate, rm_stability_amplification_fixed_point_load_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_deflection_amplification_uniform_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_deflection_amplification_uniform_load_u, rm_stability_deflection_amplification_uniform_load_f32_u, rm_stability_deflection_amplification_uniform_load_propagate, rm_stability_deflection_amplification_uniform_load_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_deflection_amplification_point_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_deflection_amplification_point_load_u, rm_stability_deflection_amplification_point_load_f32_u, rm_stability_deflection_amplification_point_load_propagate, rm_stability_deflection_amplification_point_load_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_deflection_amplification_fixed_uniform_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_deflection_amplification_fixed_uniform_load_u, rm_stability_deflection_amplification_fixed_uniform_load_f32_u, rm_stability_deflection_amplification_fixed_uniform_load_propagate, rm_stability_deflection_amplification_fixed_uniform_load_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_deflection_amplification_fixed_point_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_deflection_amplification_fixed_point_load_u, rm_stability_deflection_amplification_fixed_point_load_f32_u, rm_stability_deflection_amplification_fixed_point_load_propagate, rm_stability_deflection_amplification_fixed_point_load_propagate_f32, [p], [out]}
measured! {"Measured form of `rm_stability_euler_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_euler_load_u, rm_stability_euler_load_f32_u, rm_stability_euler_load_propagate, rm_stability_euler_load_propagate_f32, [e, i, l_eff], [out]}
measured! {"Measured form of `rm_stability_euler_stress`: measured inputs in plain order, measured outputs, then detail.", rm_stability_euler_stress_u, rm_stability_euler_stress_f32_u, rm_stability_euler_stress_propagate, rm_stability_euler_stress_propagate_f32, [e, slenderness], [out]}
measured! {"Measured form of `rm_stability_euler_slenderness`: measured inputs in plain order, measured outputs, then detail.", rm_stability_euler_slenderness_u, rm_stability_euler_slenderness_f32_u, rm_stability_euler_slenderness_propagate, rm_stability_euler_slenderness_propagate_f32, [e, stress], [out]}
measured! {"Measured form of `rm_stability_stepped_column_factor`: measured inputs in plain order, measured outputs, then detail.", rm_stability_stepped_column_factor_u, rm_stability_stepped_column_factor_f32_u, rm_stability_stepped_column_factor_propagate, rm_stability_stepped_column_factor_propagate_f32, [e, i1, l1, n1, i2, l2, n2], [out]}
measured! {"Measured form of `rm_stability_euler_load_foundation`: measured inputs in plain order, measured outputs, then detail.", rm_stability_euler_load_foundation_u, rm_stability_euler_load_foundation_f32_u, rm_stability_euler_load_foundation_propagate, rm_stability_euler_load_foundation_propagate_f32, [e, i, l, k_f], [out_k, out_m]}
measured! {"Measured form of `rm_stability_johnson_transition`: measured inputs in plain order, measured outputs, then detail.", rm_stability_johnson_transition_u, rm_stability_johnson_transition_f32_u, rm_stability_johnson_transition_propagate, rm_stability_johnson_transition_propagate_f32, [yield_stress, e], [out]}
measured! {"Measured form of `rm_stability_johnson_stress`: measured inputs in plain order, measured outputs, then detail.", rm_stability_johnson_stress_u, rm_stability_johnson_stress_f32_u, rm_stability_johnson_stress_propagate, rm_stability_johnson_stress_propagate_f32, [yield_stress, e, slenderness], [out]}
measured! {"Measured form of `rm_stability_rankine_stress`: measured inputs in plain order, measured outputs, then detail.", rm_stability_rankine_stress_u, rm_stability_rankine_stress_f32_u, rm_stability_rankine_stress_propagate, rm_stability_rankine_stress_propagate_f32, [yield_stress, e, slenderness], [out]}
measured! {"Measured form of `rm_stability_tangent_modulus`: measured inputs in plain order, measured outputs, then detail.", rm_stability_tangent_modulus_u, rm_stability_tangent_modulus_f32_u, rm_stability_tangent_modulus_propagate, rm_stability_tangent_modulus_propagate_f32, [e, sigma_02, n, sigma], [out]}
measured! {"Measured form of `rm_stability_tangent_modulus_stress`: measured inputs in plain order, measured outputs, then detail.", rm_stability_tangent_modulus_stress_u, rm_stability_tangent_modulus_stress_f32_u, rm_stability_tangent_modulus_stress_propagate, rm_stability_tangent_modulus_stress_propagate_f32, [e, sigma_02, n, slenderness], [out]}
measured! {"Measured form of `rm_stability_ltb_moment`: measured inputs in plain order, measured outputs, then detail.", rm_stability_ltb_moment_u, rm_stability_ltb_moment_f32_u, rm_stability_ltb_moment_propagate, rm_stability_ltb_moment_propagate_f32, [e, g, iy, j, cw, l, k, kw], [out]}
measured! {"Measured form of `rm_stability_ltb_length`: measured inputs in plain order, measured outputs, then detail.", rm_stability_ltb_length_u, rm_stability_ltb_length_f32_u, rm_stability_ltb_length_propagate, rm_stability_ltb_length_propagate_f32, [e, g, iy, j, cw, m], [out]}
measured! {"Measured form of `rm_stability_ltb_moment_monosymmetric`: measured inputs in plain order, measured outputs, then detail.", rm_stability_ltb_moment_monosymmetric_u, rm_stability_ltb_moment_monosymmetric_f32_u, rm_stability_ltb_moment_monosymmetric_propagate, rm_stability_ltb_moment_monosymmetric_propagate_f32, [e, g, iy, j, cw, beta_x, l], [out]}
measured! {"Measured form of `rm_stability_plate_k_compression`: measured inputs in plain order, measured outputs, then detail.", rm_stability_plate_k_compression_u, rm_stability_plate_k_compression_f32_u, rm_stability_plate_k_compression_propagate, rm_stability_plate_k_compression_propagate_f32, [alpha], [out_k, out_m]}
measured! {"Measured form of `rm_stability_plate_k_biaxial`: measured inputs in plain order, measured outputs, then detail.", rm_stability_plate_k_biaxial_u, rm_stability_plate_k_biaxial_f32_u, rm_stability_plate_k_biaxial_propagate, rm_stability_plate_k_biaxial_propagate_f32, [alpha, phi], [out_k, out_m]}
measured! {"Measured form of `rm_stability_plate_k_compression_clamped`: measured inputs in plain order, measured outputs, then detail.", rm_stability_plate_k_compression_clamped_u, rm_stability_plate_k_compression_clamped_f32_u, rm_stability_plate_k_compression_clamped_propagate, rm_stability_plate_k_compression_clamped_propagate_f32, [alpha], [out_k, out_m]}
measured! {"Measured form of `rm_stability_plate_k_compression_free_edge`: measured inputs in plain order, measured outputs, then detail.", rm_stability_plate_k_compression_free_edge_u, rm_stability_plate_k_compression_free_edge_f32_u, rm_stability_plate_k_compression_free_edge_propagate, rm_stability_plate_k_compression_free_edge_propagate_f32, [alpha, nu], [out]}
measured! {"Measured form of `rm_stability_plate_critical_stress`: measured inputs in plain order, measured outputs, then detail.", rm_stability_plate_critical_stress_u, rm_stability_plate_critical_stress_f32_u, rm_stability_plate_critical_stress_propagate, rm_stability_plate_critical_stress_propagate_f32, [k, e, nu, t, b], [out]}
measured! {"Measured form of `rm_stability_secant_max_stress`: measured inputs in plain order, measured outputs, then detail.", rm_stability_secant_max_stress_u, rm_stability_secant_max_stress_f32_u, rm_stability_secant_max_stress_propagate, rm_stability_secant_max_stress_propagate_f32, [sigma, e, slenderness, ecc], [out]}
measured! {"Measured form of `rm_stability_secant_yield_stress`: measured inputs in plain order, measured outputs, then detail.", rm_stability_secant_yield_stress_u, rm_stability_secant_yield_stress_f32_u, rm_stability_secant_yield_stress_propagate, rm_stability_secant_yield_stress_propagate_f32, [yield_stress, e, slenderness, ecc], [out]}
measured! {"Measured form of `rm_stability_secant_max_stress_unequal`: measured inputs in plain order, measured outputs, then detail.", rm_stability_secant_max_stress_unequal_u, rm_stability_secant_max_stress_unequal_f32_u, rm_stability_secant_max_stress_unequal_propagate, rm_stability_secant_max_stress_unequal_propagate_f32, [sigma, e, slenderness, ecc_a, ecc_b], [out]}
measured! {"Measured form of `rm_stability_secant_yield_stress_unequal`: measured inputs in plain order, measured outputs, then detail.", rm_stability_secant_yield_stress_unequal_u, rm_stability_secant_yield_stress_unequal_f32_u, rm_stability_secant_yield_stress_unequal_propagate, rm_stability_secant_yield_stress_unequal_propagate_f32, [yield_stress, e, slenderness, ecc_a, ecc_b], [out]}
measured! {"Measured form of `rm_stability_flexural_torsional_symmetric`: measured inputs in plain order, measured outputs, then detail.", rm_stability_flexural_torsional_symmetric_u, rm_stability_flexural_torsional_symmetric_f32_u, rm_stability_flexural_torsional_symmetric_propagate, rm_stability_flexural_torsional_symmetric_propagate_f32, [py, pz, h], [out]}
measured! {"Measured form of `rm_stability_flexural_torsional_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_flexural_torsional_load_u, rm_stability_flexural_torsional_load_f32_u, rm_stability_flexural_torsional_load_propagate, rm_stability_flexural_torsional_load_propagate_f32, [px, py, pz, x0, y0, r0], [out]}
measured! {"Measured form of `rm_stability_torsional_load`: measured inputs in plain order, measured outputs, then detail.", rm_stability_torsional_load_u, rm_stability_torsional_load_f32_u, rm_stability_torsional_load_propagate, rm_stability_torsional_load_propagate_f32, [e, g, j, cw, l_z, r0], [out]}
