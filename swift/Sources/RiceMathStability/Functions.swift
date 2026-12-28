// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.
import CRiceMathStability

/// Call `rm_stability_euler_load`.
public func eulerLoad(e: Double, i: Double, lEff: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_load(e, i, lEff, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_euler_load_f32`.
public func eulerLoad(e: Float, i: Float, lEff: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_load_f32(e, i, lEff, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_euler_load_propagate` with an uncertainty for each input.
public func eulerLoad(e: Measured, i: Measured, lEff: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, i, lEff], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_euler_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_euler_stress`.
public func eulerStress(e: Double, slenderness: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_stress(e, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_euler_stress_f32`.
public func eulerStress(e: Float, slenderness: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_stress_f32(e, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_euler_stress_propagate` with an uncertainty for each input.
public func eulerStress(e: Measured, slenderness: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, slenderness], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_euler_stress_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_euler_slenderness`.
public func eulerSlenderness(e: Double, stress: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_slenderness(e, stress, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_euler_slenderness_f32`.
public func eulerSlenderness(e: Float, stress: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_slenderness_f32(e, stress, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_euler_slenderness_propagate` with an uncertainty for each input.
public func eulerSlenderness(e: Measured, stress: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, stress], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_euler_slenderness_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_secant_max_stress`.
public func secantMaxStress(sigma: Double, e: Double, slenderness: Double, ecc: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_max_stress(sigma, e, slenderness, ecc, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_max_stress_f32`.
public func secantMaxStress(sigma: Float, e: Float, slenderness: Float, ecc: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_max_stress_f32(sigma, e, slenderness, ecc, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_max_stress_propagate` with an uncertainty for each input.
public func secantMaxStress(sigma: Measured, e: Measured, slenderness: Measured, ecc: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([sigma, e, slenderness, ecc], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_secant_max_stress_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_secant_yield_stress`.
public func secantYieldStress(yieldStress: Double, e: Double, slenderness: Double, ecc: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_yield_stress(yieldStress, e, slenderness, ecc, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_yield_stress_f32`.
public func secantYieldStress(yieldStress: Float, e: Float, slenderness: Float, ecc: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_yield_stress_f32(yieldStress, e, slenderness, ecc, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_yield_stress_propagate` with an uncertainty for each input.
public func secantYieldStress(yieldStress: Measured, e: Measured, slenderness: Measured, ecc: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([yieldStress, e, slenderness, ecc], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_secant_yield_stress_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_johnson_transition`.
public func johnsonTransition(yieldStress: Double, e: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_johnson_transition(yieldStress, e, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_johnson_transition_f32`.
public func johnsonTransition(yieldStress: Float, e: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_johnson_transition_f32(yieldStress, e, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_johnson_transition_propagate` with an uncertainty for each input.
public func johnsonTransition(yieldStress: Measured, e: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([yieldStress, e], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_johnson_transition_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_johnson_stress`.
public func johnsonStress(yieldStress: Double, e: Double, slenderness: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_johnson_stress(yieldStress, e, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_johnson_stress_f32`.
public func johnsonStress(yieldStress: Float, e: Float, slenderness: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_johnson_stress_f32(yieldStress, e, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_johnson_stress_propagate` with an uncertainty for each input.
public func johnsonStress(yieldStress: Measured, e: Measured, slenderness: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([yieldStress, e, slenderness], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_johnson_stress_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_rankine_stress`.
public func rankineStress(yieldStress: Double, e: Double, slenderness: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_rankine_stress(yieldStress, e, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_rankine_stress_f32`.
public func rankineStress(yieldStress: Float, e: Float, slenderness: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_rankine_stress_f32(yieldStress, e, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_rankine_stress_propagate` with an uncertainty for each input.
public func rankineStress(yieldStress: Measured, e: Measured, slenderness: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([yieldStress, e, slenderness], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_rankine_stress_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_k_braced`.
public func kBraced(ga: Double, gb: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_k_braced(ga, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_k_braced_f32`.
public func kBraced(ga: Float, gb: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_k_braced_f32(ga, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_k_braced_propagate` with an uncertainty for each input.
public func kBraced(ga: Measured, gb: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([ga, gb], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_k_braced_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_k_sway`.
public func kSway(ga: Double, gb: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_k_sway(ga, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_k_sway_f32`.
public func kSway(ga: Float, gb: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_k_sway_f32(ga, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_k_sway_propagate` with an uncertainty for each input.
public func kSway(ga: Measured, gb: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([ga, gb], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_k_sway_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_torsional_load`.
public func torsionalLoad(e: Double, g: Double, j: Double, cw: Double, lZ: Double, r0: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_torsional_load(e, g, j, cw, lZ, r0, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_torsional_load_f32`.
public func torsionalLoad(e: Float, g: Float, j: Float, cw: Float, lZ: Float, r0: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_torsional_load_f32(e, g, j, cw, lZ, r0, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_torsional_load_propagate` with an uncertainty for each input.
public func torsionalLoad(e: Measured, g: Measured, j: Measured, cw: Measured, lZ: Measured, r0: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, g, j, cw, lZ, r0], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_torsional_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_flexural_torsional_symmetric`.
public func flexuralTorsionalSymmetric(py: Double, pz: Double, h: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_flexural_torsional_symmetric(py, pz, h, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_flexural_torsional_symmetric_f32`.
public func flexuralTorsionalSymmetric(py: Float, pz: Float, h: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_flexural_torsional_symmetric_f32(py, pz, h, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_flexural_torsional_symmetric_propagate` with an uncertainty for each input.
public func flexuralTorsionalSymmetric(py: Measured, pz: Measured, h: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([py, pz, h], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_flexural_torsional_symmetric_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_flexural_torsional_load`.
public func flexuralTorsionalLoad(px: Double, py: Double, pz: Double, x0: Double, y0: Double, r0: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_flexural_torsional_load(px, py, pz, x0, y0, r0, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_flexural_torsional_load_f32`.
public func flexuralTorsionalLoad(px: Float, py: Float, pz: Float, x0: Float, y0: Float, r0: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_flexural_torsional_load_f32(px, py, pz, x0, y0, r0, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_flexural_torsional_load_propagate` with an uncertainty for each input.
public func flexuralTorsionalLoad(px: Measured, py: Measured, pz: Measured, x0: Measured, y0: Measured, r0: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([px, py, pz, x0, y0, r0], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_flexural_torsional_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_ltb_moment`.
public func ltbMoment(e: Double, g: Double, iy: Double, j: Double, cw: Double, l: Double, k: Double, kw: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_ltb_moment(e, g, iy, j, cw, l, k, kw, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_ltb_moment_f32`.
public func ltbMoment(e: Float, g: Float, iy: Float, j: Float, cw: Float, l: Float, k: Float, kw: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_ltb_moment_f32(e, g, iy, j, cw, l, k, kw, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_ltb_moment_propagate` with an uncertainty for each input.
public func ltbMoment(e: Measured, g: Measured, iy: Measured, j: Measured, cw: Measured, l: Measured, k: Measured, kw: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, g, iy, j, cw, l, k, kw], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_ltb_moment_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_ltb_length`.
public func ltbLength(e: Double, g: Double, iy: Double, j: Double, cw: Double, m: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_ltb_length(e, g, iy, j, cw, m, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_ltb_length_f32`.
public func ltbLength(e: Float, g: Float, iy: Float, j: Float, cw: Float, m: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_ltb_length_f32(e, g, iy, j, cw, m, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_ltb_length_propagate` with an uncertainty for each input.
public func ltbLength(e: Measured, g: Measured, iy: Measured, j: Measured, cw: Measured, m: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, g, iy, j, cw, m], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_ltb_length_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_plate_k_compression`.
public func plateKCompression(alpha: Double) throws -> KMResult<Double> {
    var outK = Double()
    var outM = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_compression(alpha, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_plate_k_compression_f32`.
public func plateKCompression(alpha: Float) throws -> KMResult<Float> {
    var outK = Float()
    var outM = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_compression_f32(alpha, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_plate_k_compression_propagate` with an uncertainty for each input.
public func plateKCompression(alpha: Measured, correlation: [Double]? = nil) throws -> [UncertainResult] {
    let rows = try runPropagate([alpha], correlation, 2) { v, s, c, ov, os, on, og, d in
        rm_stability_plate_k_compression_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows
}

/// Call `rm_stability_plate_k_biaxial`.
public func plateKBiaxial(alpha: Double, phi: Double) throws -> KMResult<Double> {
    var outK = Double()
    var outM = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_biaxial(alpha, phi, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_plate_k_biaxial_f32`.
public func plateKBiaxial(alpha: Float, phi: Float) throws -> KMResult<Float> {
    var outK = Float()
    var outM = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_biaxial_f32(alpha, phi, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_plate_k_biaxial_propagate` with an uncertainty for each input.
public func plateKBiaxial(alpha: Measured, phi: Measured, correlation: [Double]? = nil) throws -> [UncertainResult] {
    let rows = try runPropagate([alpha, phi], correlation, 2) { v, s, c, ov, os, on, og, d in
        rm_stability_plate_k_biaxial_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows
}

/// Call `rm_stability_plate_critical_stress`.
public func plateCriticalStress(k: Double, e: Double, nu: Double, t: Double, b: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_critical_stress(k, e, nu, t, b, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_plate_critical_stress_f32`.
public func plateCriticalStress(k: Float, e: Float, nu: Float, t: Float, b: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_critical_stress_f32(k, e, nu, t, b, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_plate_critical_stress_propagate` with an uncertainty for each input.
public func plateCriticalStress(k: Measured, e: Measured, nu: Measured, t: Measured, b: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([k, e, nu, t, b], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_plate_critical_stress_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_amplification_uniform_load`.
public func amplificationUniformLoad(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_uniform_load(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_uniform_load_f32`.
public func amplificationUniformLoad(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_uniform_load_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_uniform_load_propagate` with an uncertainty for each input.
public func amplificationUniformLoad(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_amplification_uniform_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_amplification_point_load`.
public func amplificationPointLoad(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_point_load(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_point_load_f32`.
public func amplificationPointLoad(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_point_load_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_point_load_propagate` with an uncertainty for each input.
public func amplificationPointLoad(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_amplification_point_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_amplification_end_moments`.
public func amplificationEndMoments(p: Double, beta: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_end_moments(p, beta, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_end_moments_f32`.
public func amplificationEndMoments(p: Float, beta: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_end_moments_f32(p, beta, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_end_moments_propagate` with an uncertainty for each input.
public func amplificationEndMoments(p: Measured, beta: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p, beta], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_amplification_end_moments_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_stepped_column_factor`.
public func steppedColumnFactor(e: Double, i1: Double, l1: Double, n1: Double, i2: Double, l2: Double, n2: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_stepped_column_factor(e, i1, l1, n1, i2, l2, n2, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_stepped_column_factor_f32`.
public func steppedColumnFactor(e: Float, i1: Float, l1: Float, n1: Float, i2: Float, l2: Float, n2: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_stepped_column_factor_f32(e, i1, l1, n1, i2, l2, n2, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_stepped_column_factor_propagate` with an uncertainty for each input.
public func steppedColumnFactor(e: Measured, i1: Measured, l1: Measured, n1: Measured, i2: Measured, l2: Measured, n2: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, i1, l1, n1, i2, l2, n2], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_stepped_column_factor_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_euler_load_foundation`.
public func eulerLoadFoundation(e: Double, i: Double, l: Double, kF: Double) throws -> KMResult<Double> {
    var outK = Double()
    var outM = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_load_foundation(e, i, l, kF, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_euler_load_foundation_f32`.
public func eulerLoadFoundation(e: Float, i: Float, l: Float, kF: Float) throws -> KMResult<Float> {
    var outK = Float()
    var outM = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_euler_load_foundation_f32(e, i, l, kF, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_euler_load_foundation_propagate` with an uncertainty for each input.
public func eulerLoadFoundation(e: Measured, i: Measured, l: Measured, kF: Measured, correlation: [Double]? = nil) throws -> [UncertainResult] {
    let rows = try runPropagate([e, i, l, kF], correlation, 2) { v, s, c, ov, os, on, og, d in
        rm_stability_euler_load_foundation_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows
}

/// Call `rm_stability_secant_max_stress_unequal`.
public func secantMaxStressUnequal(sigma: Double, e: Double, slenderness: Double, eccA: Double, eccB: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_max_stress_unequal(sigma, e, slenderness, eccA, eccB, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_max_stress_unequal_f32`.
public func secantMaxStressUnequal(sigma: Float, e: Float, slenderness: Float, eccA: Float, eccB: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_max_stress_unequal_f32(sigma, e, slenderness, eccA, eccB, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_max_stress_unequal_propagate` with an uncertainty for each input.
public func secantMaxStressUnequal(sigma: Measured, e: Measured, slenderness: Measured, eccA: Measured, eccB: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([sigma, e, slenderness, eccA, eccB], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_secant_max_stress_unequal_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_secant_yield_stress_unequal`.
public func secantYieldStressUnequal(yieldStress: Double, e: Double, slenderness: Double, eccA: Double, eccB: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_yield_stress_unequal(yieldStress, e, slenderness, eccA, eccB, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_yield_stress_unequal_f32`.
public func secantYieldStressUnequal(yieldStress: Float, e: Float, slenderness: Float, eccA: Float, eccB: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_secant_yield_stress_unequal_f32(yieldStress, e, slenderness, eccA, eccB, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_secant_yield_stress_unequal_propagate` with an uncertainty for each input.
public func secantYieldStressUnequal(yieldStress: Measured, e: Measured, slenderness: Measured, eccA: Measured, eccB: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([yieldStress, e, slenderness, eccA, eccB], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_secant_yield_stress_unequal_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_g_for_k_braced`.
public func gForKBraced(k: Double, gb: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_g_for_k_braced(k, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_g_for_k_braced_f32`.
public func gForKBraced(k: Float, gb: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_g_for_k_braced_f32(k, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_g_for_k_braced_propagate` with an uncertainty for each input.
public func gForKBraced(k: Measured, gb: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([k, gb], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_g_for_k_braced_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_g_for_k_sway`.
public func gForKSway(k: Double, gb: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_g_for_k_sway(k, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_g_for_k_sway_f32`.
public func gForKSway(k: Float, gb: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_g_for_k_sway_f32(k, gb, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_g_for_k_sway_propagate` with an uncertainty for each input.
public func gForKSway(k: Measured, gb: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([k, gb], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_g_for_k_sway_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_stability_functions`.
public func stabilityFunctions(p: Double) throws -> KMResult<Double> {
    var outK = Double()
    var outM = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_stability_functions(p, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_stability_functions_f32`.
public func stabilityFunctions(p: Float) throws -> KMResult<Float> {
    var outK = Float()
    var outM = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_stability_functions_f32(p, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_stability_functions_propagate` with an uncertainty for each input.
public func stabilityFunctions(p: Measured, correlation: [Double]? = nil) throws -> [UncertainResult] {
    let rows = try runPropagate([p], correlation, 2) { v, s, c, ov, os, on, og, d in
        rm_stability_stability_functions_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows
}

/// Call `rm_stability_amplification_fixed_uniform_end`.
public func amplificationFixedUniformEnd(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_fixed_uniform_end(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_fixed_uniform_end_f32`.
public func amplificationFixedUniformEnd(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_fixed_uniform_end_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_fixed_uniform_end_propagate` with an uncertainty for each input.
public func amplificationFixedUniformEnd(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_amplification_fixed_uniform_end_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_amplification_fixed_uniform_mid`.
public func amplificationFixedUniformMid(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_fixed_uniform_mid(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_fixed_uniform_mid_f32`.
public func amplificationFixedUniformMid(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_fixed_uniform_mid_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_fixed_uniform_mid_propagate` with an uncertainty for each input.
public func amplificationFixedUniformMid(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_amplification_fixed_uniform_mid_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_amplification_fixed_point_load`.
public func amplificationFixedPointLoad(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_fixed_point_load(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_fixed_point_load_f32`.
public func amplificationFixedPointLoad(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_amplification_fixed_point_load_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_amplification_fixed_point_load_propagate` with an uncertainty for each input.
public func amplificationFixedPointLoad(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_amplification_fixed_point_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_deflection_amplification_uniform_load`.
public func deflectionAmplificationUniformLoad(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_uniform_load(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_uniform_load_f32`.
public func deflectionAmplificationUniformLoad(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_uniform_load_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_uniform_load_propagate` with an uncertainty for each input.
public func deflectionAmplificationUniformLoad(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_deflection_amplification_uniform_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_deflection_amplification_point_load`.
public func deflectionAmplificationPointLoad(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_point_load(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_point_load_f32`.
public func deflectionAmplificationPointLoad(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_point_load_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_point_load_propagate` with an uncertainty for each input.
public func deflectionAmplificationPointLoad(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_deflection_amplification_point_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_deflection_amplification_fixed_uniform_load`.
public func deflectionAmplificationFixedUniformLoad(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_fixed_uniform_load(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_fixed_uniform_load_f32`.
public func deflectionAmplificationFixedUniformLoad(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_fixed_uniform_load_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_fixed_uniform_load_propagate` with an uncertainty for each input.
public func deflectionAmplificationFixedUniformLoad(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_deflection_amplification_fixed_uniform_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_deflection_amplification_fixed_point_load`.
public func deflectionAmplificationFixedPointLoad(p: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_fixed_point_load(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_fixed_point_load_f32`.
public func deflectionAmplificationFixedPointLoad(p: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_deflection_amplification_fixed_point_load_f32(p, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_deflection_amplification_fixed_point_load_propagate` with an uncertainty for each input.
public func deflectionAmplificationFixedPointLoad(p: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([p], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_deflection_amplification_fixed_point_load_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_tangent_modulus`.
public func tangentModulus(e: Double, sigma02: Double, n: Double, sigma: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_tangent_modulus(e, sigma02, n, sigma, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_tangent_modulus_f32`.
public func tangentModulus(e: Float, sigma02: Float, n: Float, sigma: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_tangent_modulus_f32(e, sigma02, n, sigma, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_tangent_modulus_propagate` with an uncertainty for each input.
public func tangentModulus(e: Measured, sigma02: Measured, n: Measured, sigma: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, sigma02, n, sigma], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_tangent_modulus_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_tangent_modulus_stress`.
public func tangentModulusStress(e: Double, sigma02: Double, n: Double, slenderness: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_tangent_modulus_stress(e, sigma02, n, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_tangent_modulus_stress_f32`.
public func tangentModulusStress(e: Float, sigma02: Float, n: Float, slenderness: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_tangent_modulus_stress_f32(e, sigma02, n, slenderness, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_tangent_modulus_stress_propagate` with an uncertainty for each input.
public func tangentModulusStress(e: Measured, sigma02: Measured, n: Measured, slenderness: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, sigma02, n, slenderness], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_tangent_modulus_stress_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_ltb_moment_monosymmetric`.
public func ltbMomentMonosymmetric(e: Double, g: Double, iy: Double, j: Double, cw: Double, betaX: Double, l: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_ltb_moment_monosymmetric(e, g, iy, j, cw, betaX, l, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_ltb_moment_monosymmetric_f32`.
public func ltbMomentMonosymmetric(e: Float, g: Float, iy: Float, j: Float, cw: Float, betaX: Float, l: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_ltb_moment_monosymmetric_f32(e, g, iy, j, cw, betaX, l, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_ltb_moment_monosymmetric_propagate` with an uncertainty for each input.
public func ltbMomentMonosymmetric(e: Measured, g: Measured, iy: Measured, j: Measured, cw: Measured, betaX: Measured, l: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([e, g, iy, j, cw, betaX, l], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_ltb_moment_monosymmetric_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}

/// Call `rm_stability_plate_k_compression_clamped`.
public func plateKCompressionClamped(alpha: Double) throws -> KMResult<Double> {
    var outK = Double()
    var outM = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_compression_clamped(alpha, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_plate_k_compression_clamped_f32`.
public func plateKCompressionClamped(alpha: Float) throws -> KMResult<Float> {
    var outK = Float()
    var outM = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_compression_clamped_f32(alpha, &outK, &outM, &detail)
    try checkStatus(code, detail)
    return KMResult(k: outK, m: outM)
}

/// Call `rm_stability_plate_k_compression_clamped_propagate` with an uncertainty for each input.
public func plateKCompressionClamped(alpha: Measured, correlation: [Double]? = nil) throws -> [UncertainResult] {
    let rows = try runPropagate([alpha], correlation, 2) { v, s, c, ov, os, on, og, d in
        rm_stability_plate_k_compression_clamped_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows
}

/// Call `rm_stability_plate_k_compression_free_edge`.
public func plateKCompressionFreeEdge(alpha: Double, nu: Double) throws -> Double {
    var out = Double()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_compression_free_edge(alpha, nu, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_plate_k_compression_free_edge_f32`.
public func plateKCompressionFreeEdge(alpha: Float, nu: Float) throws -> Float {
    var out = Float()
    var detail = rm_stability_error_detail()
    let code = rm_stability_plate_k_compression_free_edge_f32(alpha, nu, &out, &detail)
    try checkStatus(code, detail)
    return out
}

/// Call `rm_stability_plate_k_compression_free_edge_propagate` with an uncertainty for each input.
public func plateKCompressionFreeEdge(alpha: Measured, nu: Measured, correlation: [Double]? = nil) throws -> UncertainResult {
    let rows = try runPropagate([alpha, nu], correlation, 1) { v, s, c, ov, os, on, og, d in
        rm_stability_plate_k_compression_free_edge_propagate(v, s, c, ov, os, on, og, d)
    }
    return rows[0]
}
