// DO NOT EDIT: this file is written by tools/gen_swift.py from the C headers.
import RiceMathStability

enum ReplayTable {
    static func plain() -> [String: @Sendable ([Double]) throws -> [Double]] {
        var table: [String: @Sendable ([Double]) throws -> [Double]] = [:]
        table["euler_load"] = { v in [try eulerLoad(e: v[0], i: v[1], lEff: v[2])] }
        table["euler_stress"] = { v in [try eulerStress(e: v[0], slenderness: v[1])] }
        table["euler_slenderness"] = { v in [try eulerSlenderness(e: v[0], stress: v[1])] }
        table["secant_max_stress"] = { v in [try secantMaxStress(sigma: v[0], e: v[1], slenderness: v[2], ecc: v[3])] }
        table["secant_yield_stress"] = { v in [try secantYieldStress(yieldStress: v[0], e: v[1], slenderness: v[2], ecc: v[3])] }
        table["johnson_transition"] = { v in [try johnsonTransition(yieldStress: v[0], e: v[1])] }
        table["johnson_stress"] = { v in [try johnsonStress(yieldStress: v[0], e: v[1], slenderness: v[2])] }
        table["rankine_stress"] = { v in [try rankineStress(yieldStress: v[0], e: v[1], slenderness: v[2])] }
        table["k_braced"] = { v in [try kBraced(ga: v[0], gb: v[1])] }
        table["k_sway"] = { v in [try kSway(ga: v[0], gb: v[1])] }
        table["torsional_load"] = { v in [try torsionalLoad(e: v[0], g: v[1], j: v[2], cw: v[3], lZ: v[4], r0: v[5])] }
        table["flexural_torsional_symmetric"] = { v in [try flexuralTorsionalSymmetric(py: v[0], pz: v[1], h: v[2])] }
        table["flexural_torsional_load"] = { v in [try flexuralTorsionalLoad(px: v[0], py: v[1], pz: v[2], x0: v[3], y0: v[4], r0: v[5])] }
        table["ltb_moment"] = { v in [try ltbMoment(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], l: v[5], k: v[6], kw: v[7])] }
        table["ltb_length"] = { v in [try ltbLength(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], m: v[5])] }
        table["plate_k_compression"] = { v in let r = try plateKCompression(alpha: v[0]); return [r.k, r.m] }
        table["plate_k_biaxial"] = { v in let r = try plateKBiaxial(alpha: v[0], phi: v[1]); return [r.k, r.m] }
        table["plate_critical_stress"] = { v in [try plateCriticalStress(k: v[0], e: v[1], nu: v[2], t: v[3], b: v[4])] }
        table["amplification_uniform_load"] = { v in [try amplificationUniformLoad(p: v[0])] }
        table["amplification_point_load"] = { v in [try amplificationPointLoad(p: v[0])] }
        table["amplification_end_moments"] = { v in [try amplificationEndMoments(p: v[0], beta: v[1])] }
        table["stepped_column_factor"] = { v in [try steppedColumnFactor(e: v[0], i1: v[1], l1: v[2], n1: v[3], i2: v[4], l2: v[5], n2: v[6])] }
        table["euler_load_foundation"] = { v in let r = try eulerLoadFoundation(e: v[0], i: v[1], l: v[2], kF: v[3]); return [r.k, r.m] }
        table["secant_max_stress_unequal"] = { v in [try secantMaxStressUnequal(sigma: v[0], e: v[1], slenderness: v[2], eccA: v[3], eccB: v[4])] }
        table["secant_yield_stress_unequal"] = { v in [try secantYieldStressUnequal(yieldStress: v[0], e: v[1], slenderness: v[2], eccA: v[3], eccB: v[4])] }
        table["g_for_k_braced"] = { v in [try gForKBraced(k: v[0], gb: v[1])] }
        table["g_for_k_sway"] = { v in [try gForKSway(k: v[0], gb: v[1])] }
        table["stability_functions"] = { v in let r = try stabilityFunctions(p: v[0]); return [r.k, r.m] }
        table["amplification_fixed_uniform_end"] = { v in [try amplificationFixedUniformEnd(p: v[0])] }
        table["amplification_fixed_uniform_mid"] = { v in [try amplificationFixedUniformMid(p: v[0])] }
        table["amplification_fixed_point_load"] = { v in [try amplificationFixedPointLoad(p: v[0])] }
        table["deflection_amplification_uniform_load"] = { v in [try deflectionAmplificationUniformLoad(p: v[0])] }
        table["deflection_amplification_point_load"] = { v in [try deflectionAmplificationPointLoad(p: v[0])] }
        table["deflection_amplification_fixed_uniform_load"] = { v in [try deflectionAmplificationFixedUniformLoad(p: v[0])] }
        table["deflection_amplification_fixed_point_load"] = { v in [try deflectionAmplificationFixedPointLoad(p: v[0])] }
        table["tangent_modulus"] = { v in [try tangentModulus(e: v[0], sigma02: v[1], n: v[2], sigma: v[3])] }
        table["tangent_modulus_stress"] = { v in [try tangentModulusStress(e: v[0], sigma02: v[1], n: v[2], slenderness: v[3])] }
        table["ltb_moment_monosymmetric"] = { v in [try ltbMomentMonosymmetric(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], betaX: v[5], l: v[6])] }
        table["plate_k_compression_clamped"] = { v in let r = try plateKCompressionClamped(alpha: v[0]); return [r.k, r.m] }
        table["plate_k_compression_free_edge"] = { v in [try plateKCompressionFreeEdge(alpha: v[0], nu: v[1])] }
        return table
    }

    static func float() -> [String: @Sendable ([Float]) throws -> [Float]] {
        var table: [String: @Sendable ([Float]) throws -> [Float]] = [:]
        table["euler_load"] = { v in [try eulerLoad(e: v[0], i: v[1], lEff: v[2])] }
        table["euler_stress"] = { v in [try eulerStress(e: v[0], slenderness: v[1])] }
        table["euler_slenderness"] = { v in [try eulerSlenderness(e: v[0], stress: v[1])] }
        table["secant_max_stress"] = { v in [try secantMaxStress(sigma: v[0], e: v[1], slenderness: v[2], ecc: v[3])] }
        table["secant_yield_stress"] = { v in [try secantYieldStress(yieldStress: v[0], e: v[1], slenderness: v[2], ecc: v[3])] }
        table["johnson_transition"] = { v in [try johnsonTransition(yieldStress: v[0], e: v[1])] }
        table["johnson_stress"] = { v in [try johnsonStress(yieldStress: v[0], e: v[1], slenderness: v[2])] }
        table["rankine_stress"] = { v in [try rankineStress(yieldStress: v[0], e: v[1], slenderness: v[2])] }
        table["k_braced"] = { v in [try kBraced(ga: v[0], gb: v[1])] }
        table["k_sway"] = { v in [try kSway(ga: v[0], gb: v[1])] }
        table["torsional_load"] = { v in [try torsionalLoad(e: v[0], g: v[1], j: v[2], cw: v[3], lZ: v[4], r0: v[5])] }
        table["flexural_torsional_symmetric"] = { v in [try flexuralTorsionalSymmetric(py: v[0], pz: v[1], h: v[2])] }
        table["flexural_torsional_load"] = { v in [try flexuralTorsionalLoad(px: v[0], py: v[1], pz: v[2], x0: v[3], y0: v[4], r0: v[5])] }
        table["ltb_moment"] = { v in [try ltbMoment(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], l: v[5], k: v[6], kw: v[7])] }
        table["ltb_length"] = { v in [try ltbLength(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], m: v[5])] }
        table["plate_k_compression"] = { v in let r = try plateKCompression(alpha: v[0]); return [r.k, r.m] }
        table["plate_k_biaxial"] = { v in let r = try plateKBiaxial(alpha: v[0], phi: v[1]); return [r.k, r.m] }
        table["plate_critical_stress"] = { v in [try plateCriticalStress(k: v[0], e: v[1], nu: v[2], t: v[3], b: v[4])] }
        table["amplification_uniform_load"] = { v in [try amplificationUniformLoad(p: v[0])] }
        table["amplification_point_load"] = { v in [try amplificationPointLoad(p: v[0])] }
        table["amplification_end_moments"] = { v in [try amplificationEndMoments(p: v[0], beta: v[1])] }
        table["stepped_column_factor"] = { v in [try steppedColumnFactor(e: v[0], i1: v[1], l1: v[2], n1: v[3], i2: v[4], l2: v[5], n2: v[6])] }
        table["euler_load_foundation"] = { v in let r = try eulerLoadFoundation(e: v[0], i: v[1], l: v[2], kF: v[3]); return [r.k, r.m] }
        table["secant_max_stress_unequal"] = { v in [try secantMaxStressUnequal(sigma: v[0], e: v[1], slenderness: v[2], eccA: v[3], eccB: v[4])] }
        table["secant_yield_stress_unequal"] = { v in [try secantYieldStressUnequal(yieldStress: v[0], e: v[1], slenderness: v[2], eccA: v[3], eccB: v[4])] }
        table["g_for_k_braced"] = { v in [try gForKBraced(k: v[0], gb: v[1])] }
        table["g_for_k_sway"] = { v in [try gForKSway(k: v[0], gb: v[1])] }
        table["stability_functions"] = { v in let r = try stabilityFunctions(p: v[0]); return [r.k, r.m] }
        table["amplification_fixed_uniform_end"] = { v in [try amplificationFixedUniformEnd(p: v[0])] }
        table["amplification_fixed_uniform_mid"] = { v in [try amplificationFixedUniformMid(p: v[0])] }
        table["amplification_fixed_point_load"] = { v in [try amplificationFixedPointLoad(p: v[0])] }
        table["deflection_amplification_uniform_load"] = { v in [try deflectionAmplificationUniformLoad(p: v[0])] }
        table["deflection_amplification_point_load"] = { v in [try deflectionAmplificationPointLoad(p: v[0])] }
        table["deflection_amplification_fixed_uniform_load"] = { v in [try deflectionAmplificationFixedUniformLoad(p: v[0])] }
        table["deflection_amplification_fixed_point_load"] = { v in [try deflectionAmplificationFixedPointLoad(p: v[0])] }
        table["tangent_modulus"] = { v in [try tangentModulus(e: v[0], sigma02: v[1], n: v[2], sigma: v[3])] }
        table["tangent_modulus_stress"] = { v in [try tangentModulusStress(e: v[0], sigma02: v[1], n: v[2], slenderness: v[3])] }
        table["ltb_moment_monosymmetric"] = { v in [try ltbMomentMonosymmetric(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], betaX: v[5], l: v[6])] }
        table["plate_k_compression_clamped"] = { v in let r = try plateKCompressionClamped(alpha: v[0]); return [r.k, r.m] }
        table["plate_k_compression_free_edge"] = { v in [try plateKCompressionFreeEdge(alpha: v[0], nu: v[1])] }
        return table
    }

    static func measured() -> [String: @Sendable ([Measured]) throws -> [UncertainResult]] {
        var table: [String: @Sendable ([Measured]) throws -> [UncertainResult]] = [:]
        table["euler_load"] = { v in [try eulerLoad(e: v[0], i: v[1], lEff: v[2])] }
        table["euler_stress"] = { v in [try eulerStress(e: v[0], slenderness: v[1])] }
        table["euler_slenderness"] = { v in [try eulerSlenderness(e: v[0], stress: v[1])] }
        table["secant_max_stress"] = { v in [try secantMaxStress(sigma: v[0], e: v[1], slenderness: v[2], ecc: v[3])] }
        table["secant_yield_stress"] = { v in [try secantYieldStress(yieldStress: v[0], e: v[1], slenderness: v[2], ecc: v[3])] }
        table["johnson_transition"] = { v in [try johnsonTransition(yieldStress: v[0], e: v[1])] }
        table["johnson_stress"] = { v in [try johnsonStress(yieldStress: v[0], e: v[1], slenderness: v[2])] }
        table["rankine_stress"] = { v in [try rankineStress(yieldStress: v[0], e: v[1], slenderness: v[2])] }
        table["k_braced"] = { v in [try kBraced(ga: v[0], gb: v[1])] }
        table["k_sway"] = { v in [try kSway(ga: v[0], gb: v[1])] }
        table["torsional_load"] = { v in [try torsionalLoad(e: v[0], g: v[1], j: v[2], cw: v[3], lZ: v[4], r0: v[5])] }
        table["flexural_torsional_symmetric"] = { v in [try flexuralTorsionalSymmetric(py: v[0], pz: v[1], h: v[2])] }
        table["flexural_torsional_load"] = { v in [try flexuralTorsionalLoad(px: v[0], py: v[1], pz: v[2], x0: v[3], y0: v[4], r0: v[5])] }
        table["ltb_moment"] = { v in [try ltbMoment(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], l: v[5], k: v[6], kw: v[7])] }
        table["ltb_length"] = { v in [try ltbLength(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], m: v[5])] }
        table["plate_k_compression"] = { v in try plateKCompression(alpha: v[0]) }
        table["plate_k_biaxial"] = { v in try plateKBiaxial(alpha: v[0], phi: v[1]) }
        table["plate_critical_stress"] = { v in [try plateCriticalStress(k: v[0], e: v[1], nu: v[2], t: v[3], b: v[4])] }
        table["amplification_uniform_load"] = { v in [try amplificationUniformLoad(p: v[0])] }
        table["amplification_point_load"] = { v in [try amplificationPointLoad(p: v[0])] }
        table["amplification_end_moments"] = { v in [try amplificationEndMoments(p: v[0], beta: v[1])] }
        table["stepped_column_factor"] = { v in [try steppedColumnFactor(e: v[0], i1: v[1], l1: v[2], n1: v[3], i2: v[4], l2: v[5], n2: v[6])] }
        table["euler_load_foundation"] = { v in try eulerLoadFoundation(e: v[0], i: v[1], l: v[2], kF: v[3]) }
        table["secant_max_stress_unequal"] = { v in [try secantMaxStressUnequal(sigma: v[0], e: v[1], slenderness: v[2], eccA: v[3], eccB: v[4])] }
        table["secant_yield_stress_unequal"] = { v in [try secantYieldStressUnequal(yieldStress: v[0], e: v[1], slenderness: v[2], eccA: v[3], eccB: v[4])] }
        table["g_for_k_braced"] = { v in [try gForKBraced(k: v[0], gb: v[1])] }
        table["g_for_k_sway"] = { v in [try gForKSway(k: v[0], gb: v[1])] }
        table["stability_functions"] = { v in try stabilityFunctions(p: v[0]) }
        table["amplification_fixed_uniform_end"] = { v in [try amplificationFixedUniformEnd(p: v[0])] }
        table["amplification_fixed_uniform_mid"] = { v in [try amplificationFixedUniformMid(p: v[0])] }
        table["amplification_fixed_point_load"] = { v in [try amplificationFixedPointLoad(p: v[0])] }
        table["deflection_amplification_uniform_load"] = { v in [try deflectionAmplificationUniformLoad(p: v[0])] }
        table["deflection_amplification_point_load"] = { v in [try deflectionAmplificationPointLoad(p: v[0])] }
        table["deflection_amplification_fixed_uniform_load"] = { v in [try deflectionAmplificationFixedUniformLoad(p: v[0])] }
        table["deflection_amplification_fixed_point_load"] = { v in [try deflectionAmplificationFixedPointLoad(p: v[0])] }
        table["tangent_modulus"] = { v in [try tangentModulus(e: v[0], sigma02: v[1], n: v[2], sigma: v[3])] }
        table["tangent_modulus_stress"] = { v in [try tangentModulusStress(e: v[0], sigma02: v[1], n: v[2], slenderness: v[3])] }
        table["ltb_moment_monosymmetric"] = { v in [try ltbMomentMonosymmetric(e: v[0], g: v[1], iy: v[2], j: v[3], cw: v[4], betaX: v[5], l: v[6])] }
        table["plate_k_compression_clamped"] = { v in try plateKCompressionClamped(alpha: v[0]) }
        table["plate_k_compression_free_edge"] = { v in [try plateKCompressionFreeEdge(alpha: v[0], nu: v[1])] }
        return table
    }
}
