static int32_t call_euler_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_euler_load((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_euler_load_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_euler_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_euler_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_euler_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[3], fs[3], fov[1], fos[1], fgrad[3];
    for (int j = 0; j < 3; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_euler_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 3; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_euler_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_euler_stress((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_euler_stress_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_euler_stress(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_euler_stress_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_euler_stress_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_euler_stress_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_euler_slenderness(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_euler_slenderness((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_euler_slenderness_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_euler_slenderness_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_euler_slenderness(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_euler_slenderness_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_euler_slenderness_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_euler_slenderness_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_secant_max_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_secant_max_stress((double)a[0], (double)a[1], (double)a[2], (double)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_max_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_secant_max_stress_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_secant_max_stress(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_secant_max_stress_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_secant_max_stress_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[4], fs[4], fov[1], fos[1], fgrad[4];
    for (int j = 0; j < 4; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_secant_max_stress_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 4; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_secant_yield_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_secant_yield_stress((double)a[0], (double)a[1], (double)a[2], (double)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_yield_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_secant_yield_stress_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_secant_yield_stress(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_secant_yield_stress_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_secant_yield_stress_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[4], fs[4], fov[1], fos[1], fgrad[4];
    for (int j = 0; j < 4; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_secant_yield_stress_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 4; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_johnson_transition(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_johnson_transition((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_johnson_transition_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_johnson_transition_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_johnson_transition(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_johnson_transition_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_johnson_transition_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_johnson_transition_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_johnson_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_johnson_stress((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_johnson_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_johnson_stress_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_johnson_stress(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_johnson_stress_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_johnson_stress_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[3], fs[3], fov[1], fos[1], fgrad[3];
    for (int j = 0; j < 3; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_johnson_stress_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 3; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_rankine_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_rankine_stress((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_rankine_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_rankine_stress_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_rankine_stress(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_rankine_stress_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_rankine_stress_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[3], fs[3], fov[1], fos[1], fgrad[3];
    for (int j = 0; j < 3; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_rankine_stress_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 3; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_k_braced(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_k_braced((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_k_braced_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_k_braced_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_k_braced(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_k_braced_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_k_braced_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_k_braced_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_k_sway(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_k_sway((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_k_sway_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_k_sway_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_k_sway(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_k_sway_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_k_sway_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_k_sway_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_torsional_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_torsional_load((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_torsional_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_torsional_load_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_torsional_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_torsional_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_torsional_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[6], fs[6], fov[1], fos[1], fgrad[6];
    for (int j = 0; j < 6; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_torsional_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 6; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_flexural_torsional_symmetric(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_flexural_torsional_symmetric((double)a[0], (double)a[1], (double)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_flexural_torsional_symmetric_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_flexural_torsional_symmetric_f32((float)a[0], (float)a[1], (float)a[2], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_flexural_torsional_symmetric(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_flexural_torsional_symmetric_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_flexural_torsional_symmetric_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[3], fs[3], fov[1], fos[1], fgrad[3];
    for (int j = 0; j < 3; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_flexural_torsional_symmetric_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 3; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_flexural_torsional_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_flexural_torsional_load((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_flexural_torsional_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_flexural_torsional_load_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_flexural_torsional_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_flexural_torsional_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_flexural_torsional_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[6], fs[6], fov[1], fos[1], fgrad[6];
    for (int j = 0; j < 6; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_flexural_torsional_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 6; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_ltb_moment(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_ltb_moment((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], (double)a[7], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_ltb_moment_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_ltb_moment_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_ltb_moment(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_ltb_moment_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_ltb_moment_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[8], fs[8], fov[1], fos[1], fgrad[8];
    for (int j = 0; j < 8; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_ltb_moment_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 8; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_ltb_length(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_ltb_length((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_ltb_length_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_ltb_length_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_ltb_length(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_ltb_length_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_ltb_length_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[6], fs[6], fov[1], fos[1], fgrad[6];
    for (int j = 0; j < 6; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_ltb_length_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 6; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_plate_k_compression(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_compression((double)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_plate_k_compression_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_compression_f32((float)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t propagate_plate_k_compression(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_plate_k_compression_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_plate_k_compression_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[2], fos[2], fgrad[2];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_plate_k_compression_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 2; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_plate_k_biaxial(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_biaxial((double)a[0], (double)a[1], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_plate_k_biaxial_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_biaxial_f32((float)a[0], (float)a[1], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t propagate_plate_k_biaxial(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_plate_k_biaxial_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_plate_k_biaxial_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[2], fos[2], fgrad[4];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_plate_k_biaxial_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 2; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 4; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_plate_critical_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_plate_critical_stress((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_plate_critical_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_plate_critical_stress_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_plate_critical_stress(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_plate_critical_stress_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_plate_critical_stress_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[5], fs[5], fov[1], fos[1], fgrad[5];
    for (int j = 0; j < 5; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_plate_critical_stress_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 5; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_amplification_uniform_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_uniform_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_uniform_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_uniform_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_amplification_uniform_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_amplification_uniform_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_amplification_uniform_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_amplification_uniform_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_amplification_point_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_point_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_point_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_point_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_amplification_point_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_amplification_point_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_amplification_point_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_amplification_point_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_amplification_end_moments(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_end_moments((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_end_moments_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_end_moments_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_amplification_end_moments(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_amplification_end_moments_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_amplification_end_moments_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_amplification_end_moments_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_stepped_column_factor(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_stepped_column_factor((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_stepped_column_factor_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_stepped_column_factor_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_stepped_column_factor(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_stepped_column_factor_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_stepped_column_factor_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[7], fs[7], fov[1], fos[1], fgrad[7];
    for (int j = 0; j < 7; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_stepped_column_factor_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 7; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_euler_load_foundation(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0, v1 = 0;
    int32_t code = rm_stability_euler_load_foundation((double)a[0], (double)a[1], (double)a[2], (double)a[3], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_euler_load_foundation_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0, v1 = 0;
    int32_t code = rm_stability_euler_load_foundation_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t propagate_euler_load_foundation(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_euler_load_foundation_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_euler_load_foundation_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[4], fs[4], fov[2], fos[2], fgrad[8];
    for (int j = 0; j < 4; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_euler_load_foundation_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 2; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 8; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_secant_max_stress_unequal(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_secant_max_stress_unequal((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_max_stress_unequal_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_secant_max_stress_unequal_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_secant_max_stress_unequal(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_secant_max_stress_unequal_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_secant_max_stress_unequal_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[5], fs[5], fov[1], fos[1], fgrad[5];
    for (int j = 0; j < 5; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_secant_max_stress_unequal_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 5; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_secant_yield_stress_unequal(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_secant_yield_stress_unequal((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_secant_yield_stress_unequal_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_secant_yield_stress_unequal_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_secant_yield_stress_unequal(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_secant_yield_stress_unequal_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_secant_yield_stress_unequal_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[5], fs[5], fov[1], fos[1], fgrad[5];
    for (int j = 0; j < 5; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_secant_yield_stress_unequal_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 5; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_g_for_k_braced(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_g_for_k_braced((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_g_for_k_braced_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_g_for_k_braced_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_g_for_k_braced(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_g_for_k_braced_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_g_for_k_braced_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_g_for_k_braced_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_g_for_k_sway(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_g_for_k_sway((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_g_for_k_sway_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_g_for_k_sway_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_g_for_k_sway(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_g_for_k_sway_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_g_for_k_sway_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_g_for_k_sway_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_stability_functions(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0, v1 = 0;
    int32_t code = rm_stability_stability_functions((double)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_stability_functions_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0, v1 = 0;
    int32_t code = rm_stability_stability_functions_f32((float)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t propagate_stability_functions(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_stability_functions_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_stability_functions_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[2], fos[2], fgrad[2];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_stability_functions_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 2; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_amplification_fixed_uniform_end(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_fixed_uniform_end((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_fixed_uniform_end_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_fixed_uniform_end_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_amplification_fixed_uniform_end(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_amplification_fixed_uniform_end_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_amplification_fixed_uniform_end_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_amplification_fixed_uniform_end_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_amplification_fixed_uniform_mid(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_fixed_uniform_mid((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_fixed_uniform_mid_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_fixed_uniform_mid_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_amplification_fixed_uniform_mid(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_amplification_fixed_uniform_mid_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_amplification_fixed_uniform_mid_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_amplification_fixed_uniform_mid_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_amplification_fixed_point_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_amplification_fixed_point_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_amplification_fixed_point_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_amplification_fixed_point_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_amplification_fixed_point_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_amplification_fixed_point_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_amplification_fixed_point_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_amplification_fixed_point_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_deflection_amplification_uniform_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_deflection_amplification_uniform_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_deflection_amplification_uniform_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_deflection_amplification_uniform_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_deflection_amplification_uniform_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_deflection_amplification_uniform_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_deflection_amplification_uniform_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_deflection_amplification_uniform_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_deflection_amplification_point_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_deflection_amplification_point_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_deflection_amplification_point_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_deflection_amplification_point_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_deflection_amplification_point_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_deflection_amplification_point_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_deflection_amplification_point_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_deflection_amplification_point_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_deflection_amplification_fixed_uniform_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_deflection_amplification_fixed_uniform_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_deflection_amplification_fixed_uniform_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_deflection_amplification_fixed_uniform_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_deflection_amplification_fixed_uniform_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_deflection_amplification_fixed_uniform_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_deflection_amplification_fixed_uniform_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_deflection_amplification_fixed_uniform_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_deflection_amplification_fixed_point_load(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_deflection_amplification_fixed_point_load((double)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_deflection_amplification_fixed_point_load_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_deflection_amplification_fixed_point_load_f32((float)a[0], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_deflection_amplification_fixed_point_load(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_deflection_amplification_fixed_point_load_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_deflection_amplification_fixed_point_load_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[1], fos[1], fgrad[1];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_deflection_amplification_fixed_point_load_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 1; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_tangent_modulus(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_tangent_modulus((double)a[0], (double)a[1], (double)a[2], (double)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_tangent_modulus_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_tangent_modulus_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_tangent_modulus(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_tangent_modulus_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_tangent_modulus_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[4], fs[4], fov[1], fos[1], fgrad[4];
    for (int j = 0; j < 4; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_tangent_modulus_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 4; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_tangent_modulus_stress(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_tangent_modulus_stress((double)a[0], (double)a[1], (double)a[2], (double)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_tangent_modulus_stress_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_tangent_modulus_stress_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_tangent_modulus_stress(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_tangent_modulus_stress_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_tangent_modulus_stress_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[4], fs[4], fov[1], fos[1], fgrad[4];
    for (int j = 0; j < 4; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_tangent_modulus_stress_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 4; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_ltb_moment_monosymmetric(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_ltb_moment_monosymmetric((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_ltb_moment_monosymmetric_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_ltb_moment_monosymmetric_f32((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_ltb_moment_monosymmetric(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_ltb_moment_monosymmetric_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_ltb_moment_monosymmetric_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[7], fs[7], fov[1], fos[1], fgrad[7];
    for (int j = 0; j < 7; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_ltb_moment_monosymmetric_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 7; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_plate_k_compression_clamped(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_compression_clamped((double)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t call_plate_k_compression_clamped_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0, v1 = 0;
    int32_t code = rm_stability_plate_k_compression_clamped_f32((float)a[0], &v0, &v1, detail);
    out[0] = (double)v0;
    out[1] = (double)v1;
    return code;
}
static int32_t propagate_plate_k_compression_clamped(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_plate_k_compression_clamped_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_plate_k_compression_clamped_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[1], fs[1], fov[2], fos[2], fgrad[2];
    for (int j = 0; j < 1; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_plate_k_compression_clamped_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 2; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static int32_t call_plate_k_compression_free_edge(const double *a, double *out,
    rm_stability_error_detail *detail) {
    double v0 = 0;
    int32_t code = rm_stability_plate_k_compression_free_edge((double)a[0], (double)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t call_plate_k_compression_free_edge_f32(const double *a, double *out,
    rm_stability_error_detail *detail) {
    float v0 = 0;
    int32_t code = rm_stability_plate_k_compression_free_edge_f32((float)a[0], (float)a[1], &v0, detail);
    out[0] = (double)v0;
    return code;
}
static int32_t propagate_plate_k_compression_free_edge(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    return rm_stability_plate_k_compression_free_edge_propagate(a, s, NULL, ov, os, note, grad, detail);
}
static int32_t propagate_plate_k_compression_free_edge_f32(const double *a, const double *s, double *ov, double *os, int32_t *note,
    double *grad, rm_stability_error_detail *detail) {
    float fa[2], fs[2], fov[1], fos[1], fgrad[2];
    for (int j = 0; j < 2; ++j) {
        fa[j] = (float)a[j];
        fs[j] = (float)s[j];
    }
    const int32_t code = rm_stability_plate_k_compression_free_edge_propagate_f32(fa, fs, NULL, fov, fos, note, fgrad, detail);
    if (code == 0) {
        for (int j = 0; j < 1; ++j) {
            ov[j] = (double)fov[j];
            os[j] = (double)fos[j];
        }
        for (int j = 0; j < 2; ++j) {
            grad[j] = (double)fgrad[j];
        }
    }
    return code;
}
static const binding bindings[] = {
    {"euler_load", 3, 1, {"out"}, {"e", "i", "l_eff"}, call_euler_load, call_euler_load_f32, propagate_euler_load, propagate_euler_load_f32},
    {"euler_stress", 2, 1, {"out"}, {"e", "slenderness"}, call_euler_stress, call_euler_stress_f32, propagate_euler_stress, propagate_euler_stress_f32},
    {"euler_slenderness", 2, 1, {"out"}, {"e", "stress"}, call_euler_slenderness, call_euler_slenderness_f32, propagate_euler_slenderness, propagate_euler_slenderness_f32},
    {"secant_max_stress", 4, 1, {"out"}, {"sigma", "e", "slenderness", "ecc"}, call_secant_max_stress, call_secant_max_stress_f32, propagate_secant_max_stress, propagate_secant_max_stress_f32},
    {"secant_yield_stress", 4, 1, {"out"}, {"yield_stress", "e", "slenderness", "ecc"}, call_secant_yield_stress, call_secant_yield_stress_f32, propagate_secant_yield_stress, propagate_secant_yield_stress_f32},
    {"johnson_transition", 2, 1, {"out"}, {"yield_stress", "e"}, call_johnson_transition, call_johnson_transition_f32, propagate_johnson_transition, propagate_johnson_transition_f32},
    {"johnson_stress", 3, 1, {"out"}, {"yield_stress", "e", "slenderness"}, call_johnson_stress, call_johnson_stress_f32, propagate_johnson_stress, propagate_johnson_stress_f32},
    {"rankine_stress", 3, 1, {"out"}, {"yield_stress", "e", "slenderness"}, call_rankine_stress, call_rankine_stress_f32, propagate_rankine_stress, propagate_rankine_stress_f32},
    {"k_braced", 2, 1, {"out"}, {"ga", "gb"}, call_k_braced, call_k_braced_f32, propagate_k_braced, propagate_k_braced_f32},
    {"k_sway", 2, 1, {"out"}, {"ga", "gb"}, call_k_sway, call_k_sway_f32, propagate_k_sway, propagate_k_sway_f32},
    {"torsional_load", 6, 1, {"out"}, {"e", "g", "j", "cw", "l_z", "r0"}, call_torsional_load, call_torsional_load_f32, propagate_torsional_load, propagate_torsional_load_f32},
    {"flexural_torsional_symmetric", 3, 1, {"out"}, {"py", "pz", "h"}, call_flexural_torsional_symmetric, call_flexural_torsional_symmetric_f32, propagate_flexural_torsional_symmetric, propagate_flexural_torsional_symmetric_f32},
    {"flexural_torsional_load", 6, 1, {"out"}, {"px", "py", "pz", "x0", "y0", "r0"}, call_flexural_torsional_load, call_flexural_torsional_load_f32, propagate_flexural_torsional_load, propagate_flexural_torsional_load_f32},
    {"ltb_moment", 8, 1, {"out"}, {"e", "g", "iy", "j", "cw", "l", "k", "kw"}, call_ltb_moment, call_ltb_moment_f32, propagate_ltb_moment, propagate_ltb_moment_f32},
    {"ltb_length", 6, 1, {"out"}, {"e", "g", "iy", "j", "cw", "m"}, call_ltb_length, call_ltb_length_f32, propagate_ltb_length, propagate_ltb_length_f32},
    {"plate_k_compression", 1, 2, {"out_k", "out_m"}, {"alpha"}, call_plate_k_compression, call_plate_k_compression_f32, propagate_plate_k_compression, propagate_plate_k_compression_f32},
    {"plate_k_biaxial", 2, 2, {"out_k", "out_m"}, {"alpha", "phi"}, call_plate_k_biaxial, call_plate_k_biaxial_f32, propagate_plate_k_biaxial, propagate_plate_k_biaxial_f32},
    {"plate_critical_stress", 5, 1, {"out"}, {"k", "e", "nu", "t", "b"}, call_plate_critical_stress, call_plate_critical_stress_f32, propagate_plate_critical_stress, propagate_plate_critical_stress_f32},
    {"amplification_uniform_load", 1, 1, {"out"}, {"p"}, call_amplification_uniform_load, call_amplification_uniform_load_f32, propagate_amplification_uniform_load, propagate_amplification_uniform_load_f32},
    {"amplification_point_load", 1, 1, {"out"}, {"p"}, call_amplification_point_load, call_amplification_point_load_f32, propagate_amplification_point_load, propagate_amplification_point_load_f32},
    {"amplification_end_moments", 2, 1, {"out"}, {"p", "beta"}, call_amplification_end_moments, call_amplification_end_moments_f32, propagate_amplification_end_moments, propagate_amplification_end_moments_f32},
    {"stepped_column_factor", 7, 1, {"out"}, {"e", "i1", "l1", "n1", "i2", "l2", "n2"}, call_stepped_column_factor, call_stepped_column_factor_f32, propagate_stepped_column_factor, propagate_stepped_column_factor_f32},
    {"euler_load_foundation", 4, 2, {"out_k", "out_m"}, {"e", "i", "l", "k_f"}, call_euler_load_foundation, call_euler_load_foundation_f32, propagate_euler_load_foundation, propagate_euler_load_foundation_f32},
    {"secant_max_stress_unequal", 5, 1, {"out"}, {"sigma", "e", "slenderness", "ecc_a", "ecc_b"}, call_secant_max_stress_unequal, call_secant_max_stress_unequal_f32, propagate_secant_max_stress_unequal, propagate_secant_max_stress_unequal_f32},
    {"secant_yield_stress_unequal", 5, 1, {"out"}, {"yield_stress", "e", "slenderness", "ecc_a", "ecc_b"}, call_secant_yield_stress_unequal, call_secant_yield_stress_unequal_f32, propagate_secant_yield_stress_unequal, propagate_secant_yield_stress_unequal_f32},
    {"g_for_k_braced", 2, 1, {"out"}, {"k", "gb"}, call_g_for_k_braced, call_g_for_k_braced_f32, propagate_g_for_k_braced, propagate_g_for_k_braced_f32},
    {"g_for_k_sway", 2, 1, {"out"}, {"k", "gb"}, call_g_for_k_sway, call_g_for_k_sway_f32, propagate_g_for_k_sway, propagate_g_for_k_sway_f32},
    {"stability_functions", 1, 2, {"out_k", "out_m"}, {"p"}, call_stability_functions, call_stability_functions_f32, propagate_stability_functions, propagate_stability_functions_f32},
    {"amplification_fixed_uniform_end", 1, 1, {"out"}, {"p"}, call_amplification_fixed_uniform_end, call_amplification_fixed_uniform_end_f32, propagate_amplification_fixed_uniform_end, propagate_amplification_fixed_uniform_end_f32},
    {"amplification_fixed_uniform_mid", 1, 1, {"out"}, {"p"}, call_amplification_fixed_uniform_mid, call_amplification_fixed_uniform_mid_f32, propagate_amplification_fixed_uniform_mid, propagate_amplification_fixed_uniform_mid_f32},
    {"amplification_fixed_point_load", 1, 1, {"out"}, {"p"}, call_amplification_fixed_point_load, call_amplification_fixed_point_load_f32, propagate_amplification_fixed_point_load, propagate_amplification_fixed_point_load_f32},
    {"deflection_amplification_uniform_load", 1, 1, {"out"}, {"p"}, call_deflection_amplification_uniform_load, call_deflection_amplification_uniform_load_f32, propagate_deflection_amplification_uniform_load, propagate_deflection_amplification_uniform_load_f32},
    {"deflection_amplification_point_load", 1, 1, {"out"}, {"p"}, call_deflection_amplification_point_load, call_deflection_amplification_point_load_f32, propagate_deflection_amplification_point_load, propagate_deflection_amplification_point_load_f32},
    {"deflection_amplification_fixed_uniform_load", 1, 1, {"out"}, {"p"}, call_deflection_amplification_fixed_uniform_load, call_deflection_amplification_fixed_uniform_load_f32, propagate_deflection_amplification_fixed_uniform_load, propagate_deflection_amplification_fixed_uniform_load_f32},
    {"deflection_amplification_fixed_point_load", 1, 1, {"out"}, {"p"}, call_deflection_amplification_fixed_point_load, call_deflection_amplification_fixed_point_load_f32, propagate_deflection_amplification_fixed_point_load, propagate_deflection_amplification_fixed_point_load_f32},
    {"tangent_modulus", 4, 1, {"out"}, {"e", "sigma_02", "n", "sigma"}, call_tangent_modulus, call_tangent_modulus_f32, propagate_tangent_modulus, propagate_tangent_modulus_f32},
    {"tangent_modulus_stress", 4, 1, {"out"}, {"e", "sigma_02", "n", "slenderness"}, call_tangent_modulus_stress, call_tangent_modulus_stress_f32, propagate_tangent_modulus_stress, propagate_tangent_modulus_stress_f32},
    {"ltb_moment_monosymmetric", 7, 1, {"out"}, {"e", "g", "iy", "j", "cw", "beta_x", "l"}, call_ltb_moment_monosymmetric, call_ltb_moment_monosymmetric_f32, propagate_ltb_moment_monosymmetric, propagate_ltb_moment_monosymmetric_f32},
    {"plate_k_compression_clamped", 1, 2, {"out_k", "out_m"}, {"alpha"}, call_plate_k_compression_clamped, call_plate_k_compression_clamped_f32, propagate_plate_k_compression_clamped, propagate_plate_k_compression_clamped_f32},
    {"plate_k_compression_free_edge", 2, 1, {"out"}, {"alpha", "nu"}, call_plate_k_compression_free_edge, call_plate_k_compression_free_edge_f32, propagate_plate_k_compression_free_edge, propagate_plate_k_compression_free_edge_f32},
};
