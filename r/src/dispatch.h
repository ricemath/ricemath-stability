/* Calls by number of inputs and outputs. */
static int32_t call64(void *f, int nin, int nout, const double *a, double *o,
                      rm_stability_error_detail *d) {
    if (nin == 1 && nout == 1) {
        return ((int32_t (*)(double, double*, rm_stability_error_detail*))f)((double)a[0], &o[0], d);
    }
    if (nin == 1 && nout == 2) {
        return ((int32_t (*)(double, double*, double*, rm_stability_error_detail*))f)((double)a[0], &o[0], &o[1], d);
    }
    if (nin == 2 && nout == 1) {
        return ((int32_t (*)(double, double, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], &o[0], d);
    }
    if (nin == 2 && nout == 2) {
        return ((int32_t (*)(double, double, double*, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], &o[0], &o[1], d);
    }
    if (nin == 3 && nout == 1) {
        return ((int32_t (*)(double, double, double, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], &o[0], d);
    }
    if (nin == 3 && nout == 2) {
        return ((int32_t (*)(double, double, double, double*, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], &o[0], &o[1], d);
    }
    if (nin == 4 && nout == 1) {
        return ((int32_t (*)(double, double, double, double, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], &o[0], d);
    }
    if (nin == 4 && nout == 2) {
        return ((int32_t (*)(double, double, double, double, double*, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], &o[0], &o[1], d);
    }
    if (nin == 5 && nout == 1) {
        return ((int32_t (*)(double, double, double, double, double, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], &o[0], d);
    }
    if (nin == 5 && nout == 2) {
        return ((int32_t (*)(double, double, double, double, double, double*, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], &o[0], &o[1], d);
    }
    if (nin == 6 && nout == 1) {
        return ((int32_t (*)(double, double, double, double, double, double, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &o[0], d);
    }
    if (nin == 6 && nout == 2) {
        return ((int32_t (*)(double, double, double, double, double, double, double*, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], &o[0], &o[1], d);
    }
    if (nin == 7 && nout == 1) {
        return ((int32_t (*)(double, double, double, double, double, double, double, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], &o[0], d);
    }
    if (nin == 7 && nout == 2) {
        return ((int32_t (*)(double, double, double, double, double, double, double, double*, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], &o[0], &o[1], d);
    }
    if (nin == 8 && nout == 1) {
        return ((int32_t (*)(double, double, double, double, double, double, double, double, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], (double)a[7], &o[0], d);
    }
    if (nin == 8 && nout == 2) {
        return ((int32_t (*)(double, double, double, double, double, double, double, double, double*, double*, rm_stability_error_detail*))f)((double)a[0], (double)a[1], (double)a[2], (double)a[3], (double)a[4], (double)a[5], (double)a[6], (double)a[7], &o[0], &o[1], d);
    }
    return RM_STABILITY_INVALID_INPUT;
}
static int32_t call32(void *f, int nin, int nout, const double *a, float *o,
                      rm_stability_error_detail *d) {
    if (nin == 1 && nout == 1) {
        return ((int32_t (*)(float, float*, rm_stability_error_detail*))f)((float)a[0], &o[0], d);
    }
    if (nin == 1 && nout == 2) {
        return ((int32_t (*)(float, float*, float*, rm_stability_error_detail*))f)((float)a[0], &o[0], &o[1], d);
    }
    if (nin == 2 && nout == 1) {
        return ((int32_t (*)(float, float, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], &o[0], d);
    }
    if (nin == 2 && nout == 2) {
        return ((int32_t (*)(float, float, float*, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], &o[0], &o[1], d);
    }
    if (nin == 3 && nout == 1) {
        return ((int32_t (*)(float, float, float, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], &o[0], d);
    }
    if (nin == 3 && nout == 2) {
        return ((int32_t (*)(float, float, float, float*, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], &o[0], &o[1], d);
    }
    if (nin == 4 && nout == 1) {
        return ((int32_t (*)(float, float, float, float, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], &o[0], d);
    }
    if (nin == 4 && nout == 2) {
        return ((int32_t (*)(float, float, float, float, float*, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], &o[0], &o[1], d);
    }
    if (nin == 5 && nout == 1) {
        return ((int32_t (*)(float, float, float, float, float, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &o[0], d);
    }
    if (nin == 5 && nout == 2) {
        return ((int32_t (*)(float, float, float, float, float, float*, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], &o[0], &o[1], d);
    }
    if (nin == 6 && nout == 1) {
        return ((int32_t (*)(float, float, float, float, float, float, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &o[0], d);
    }
    if (nin == 6 && nout == 2) {
        return ((int32_t (*)(float, float, float, float, float, float, float*, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], &o[0], &o[1], d);
    }
    if (nin == 7 && nout == 1) {
        return ((int32_t (*)(float, float, float, float, float, float, float, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], &o[0], d);
    }
    if (nin == 7 && nout == 2) {
        return ((int32_t (*)(float, float, float, float, float, float, float, float*, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], &o[0], &o[1], d);
    }
    if (nin == 8 && nout == 1) {
        return ((int32_t (*)(float, float, float, float, float, float, float, float, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7], &o[0], d);
    }
    if (nin == 8 && nout == 2) {
        return ((int32_t (*)(float, float, float, float, float, float, float, float, float*, float*, rm_stability_error_detail*))f)((float)a[0], (float)a[1], (float)a[2], (float)a[3], (float)a[4], (float)a[5], (float)a[6], (float)a[7], &o[0], &o[1], d);
    }
    return RM_STABILITY_INVALID_INPUT;
}
