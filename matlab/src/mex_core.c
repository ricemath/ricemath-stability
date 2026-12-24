/* Stateless MEX bridge. Copyright (c) 2026 Kevin J. Rice. */
#include <stdbool.h>
#include <string.h>
#include "mex.h"
#include "ricemath_stability.h"
#include "ricemath_stability_uncertain.h"

typedef int32_t (*calculation)(const double *, double *, rm_stability_error_detail *);
typedef int32_t (*propagation)(const double *, const double *, double *, double *, int32_t *,
                               double *, rm_stability_error_detail *);
typedef struct {
    const char *name;
    int inputs;
    int outputs;
    const char *fields[2];
    const char *args[8];
    calculation f64;
    calculation f32;
    propagation p64;
    propagation p32;
} binding;
#include "ricemath_stability_mex_table.h"

static void invalid(const char *reason) {
    mexErrMsgIdAndTxt("ricemath:stability:invalid_input", "%s", reason);
}

static double element(const mxArray *array, size_t index) {
    if (mxIsSingle(array)) {
        const float *values = mxGetData(array);
        return (double)values[index];
    }
    const double *values = mxGetData(array);
    return values[index];
}

static void store(const mxArray *array, size_t index, double value) {
    if (mxIsSingle(array)) {
        float *values = mxGetData(array);
        values[index] = (float)value;
    } else {
        double *values = mxGetData(array);
        values[index] = value;
    }
}

static void validate(const binding *entry, const mxArray **args) {
    for (int j = 0; j < entry->inputs; ++j) {
        if (mxIsSparse(args[j]) || mxIsComplex(args[j]) ||
            mxGetClassID(args[j]) != mxGetClassID(args[0]) ||
            !(mxIsSingle(args[j]) || mxIsDouble(args[j])) ||
            mxGetNumberOfDimensions(args[j]) != mxGetNumberOfDimensions(args[0]) ||
            memcmp(mxGetDimensions(args[j]), mxGetDimensions(args[0]),
                   (size_t)mxGetNumberOfDimensions(args[0]) * sizeof(mwSize)) != 0) {
            invalid("Gateway inputs must have equal shape and floating precision");
        }
    }
}

static mxArray *integer(uint64_t value) {
    mxArray *result = mxCreateNumericMatrix(1, 1, mxUINT64_CLASS, mxREAL);
    uint64_t *data = mxGetData(result);
    *data = value;
    return result;
}

static mxArray *error_detail(const rm_stability_error_detail *detail) {
    const char *fields[] = {"status", "kind_name", "set", "field", "reason", "expected",
                            "found", "index", "expected_value", "found_value"};
    mxArray *result = mxCreateStructMatrix(1, 1, 10, fields);
    mxSetField(result, 0, "status", mxCreateDoubleScalar((double)detail->code));
    mxSetField(result, 0, "kind_name", mxCreateString(rm_stability_error_kind_name(detail->code)));
    mxSetField(result, 0, "set", mxCreateDoubleScalar((double)detail->set));
    mxSetField(result, 0, "field", mxCreateString(detail->field));
    mxSetField(result, 0, "reason", mxCreateString(detail->reason));
    mxSetField(result, 0, "expected", integer(detail->expected));
    mxSetField(result, 0, "found", integer(detail->found));
    mxSetField(result, 0, "index", integer(detail->index));
    mxSetField(result, 0, "expected_value", mxCreateDoubleScalar(detail->expected_value));
    mxSetField(result, 0, "found_value", mxCreateDoubleScalar(detail->found_value));
    return result;
}

static void discard_outputs(const binding *entry, mxArray **outputs) {
    for (int j = 0; j < entry->outputs && j < 2; ++j) {
        mxDestroyArray(outputs[j]);
    }
}

static void evaluate(const binding *entry, mxArray **result, mxArray **fault, const mxArray **args) {
    validate(entry, args);
    const bool narrow = mxIsSingle(args[0]);
    mxArray *outputs[2] = {NULL, NULL};
    for (int j = 0; j < entry->outputs && j < 2; ++j) {
        outputs[j] = mxCreateNumericArray(mxGetNumberOfDimensions(args[0]),
            mxGetDimensions(args[0]), narrow ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    }
    for (size_t i = 0; i < mxGetNumberOfElements(args[0]); ++i) {
        double inputs[8] = {0};
        double values[2] = {0};
        rm_stability_error_detail detail = {0};
        for (int j = 0; j < entry->inputs && j < 8; ++j) {
            inputs[j] = element(args[j], i);
        }
        const int32_t code = (narrow ? entry->f32 : entry->f64)(inputs, values, &detail);
        if (code != 0) {
            discard_outputs(entry, outputs);
            *result = mxCreateDoubleMatrix(0, 0, mxREAL);
            *fault = error_detail(&detail);
            return;
        }
        for (int j = 0; j < entry->outputs && j < 2; ++j) {
            store(outputs[j], i, values[j]);
        }
    }
    const rm_stability_error_detail success = {0};
    *fault = error_detail(&success);
    *result = outputs[0];
    if (entry->outputs > 1) {
        const char *fields[2] = {entry->fields[0], entry->fields[1]};
        *result = mxCreateStructMatrix(1, 1, 2, fields);
        for (int j = 0; j < entry->outputs && j < 2; ++j) {
            mxSetFieldByNumber(*result, 0, j, outputs[j]);
        }
    }
}

/* Records are inspected only after a non-number is found, so the numeric path is unchanged. */
static bool has_record(const binding *entry, const mxArray **args) {
    for (int j = 0; j < entry->inputs; ++j) {
        if (!(mxIsDouble(args[j]) || mxIsSingle(args[j])) && mxIsStruct(args[j])) {
            return true;
        }
    }
    return false;
}

static bool real_scalar(const mxArray *array, mxClassID kind) {
    return array != NULL && mxGetClassID(array) == kind && !mxIsSparse(array) &&
           !mxIsComplex(array) && mxGetNumberOfElements(array) == 1 &&
           (mxIsSingle(array) || mxIsDouble(array));
}

/* Read one argument: a plain scalar number or a scalar struct with value and std_dev. */
static void read_input(const mxArray *arg, mxClassID kind, double *value, double *dev) {
    const mxArray *number = arg;
    const mxArray *spread = NULL;
    if (mxIsStruct(arg)) {
        if (mxGetNumberOfElements(arg) != 1) {
            invalid("Uncertain inputs must be scalar structs, not struct arrays");
        }
        number = mxGetField(arg, 0, "value");
        spread = mxGetField(arg, 0, "std_dev");
        if (number == NULL || spread == NULL) {
            invalid("Uncertain inputs need the fields value and std_dev");
        }
        if (!real_scalar(spread, kind)) {
            invalid("invalid input std_dev: must be a real scalar of the same precision");
        }
    }
    if (!real_scalar(number, kind)) {
        invalid("Uncertain calls need real scalars of equal floating precision");
    }
    *value = element(number, 0);
    *dev = spread == NULL ? 0.0 : element(spread, 0);
}

static mxArray *scalar_of(bool narrow, double value) {
    mxArray *result = mxCreateNumericMatrix(1, 1, narrow ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    store(result, 0, value);
    return result;
}

static mxArray *measured(bool narrow, double value, double dev, const double *row, int count) {
    const char *fields[3] = {"value", "std_dev", "gradient"};
    mxArray *result = mxCreateStructMatrix(1, 1, 3, fields);
    mxArray *gradient = mxCreateNumericMatrix(1, (mwSize)count,
        narrow ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    for (int j = 0; j < count; ++j) {
        store(gradient, (size_t)j, row[j]);
    }
    mxSetField(result, 0, "value", scalar_of(narrow, value));
    mxSetField(result, 0, "std_dev", scalar_of(narrow, dev));
    mxSetField(result, 0, "gradient", gradient);
    return result;
}

static void warn_limit(const binding *entry, int32_t note) {
    const int32_t place = note / 256 - 1;
    if (place >= 0 && place < entry->inputs) {
        mexWarnMsgIdAndTxt("ricemath:stability:near_limit",
            "near_limit: input %s is within two standard deviations of its range",
            entry->args[place]);
    } else {
        mexWarnMsgIdAndTxt("ricemath:stability:near_limit", "near_limit: result is near a seam");
    }
}

static void evaluate_record(const binding *entry, mxArray **result, mxArray **fault,
                            const mxArray **args) {
    const mxClassID kind = mxIsStruct(args[0]) && mxGetField(args[0], 0, "value") != NULL
        ? mxGetClassID(mxGetField(args[0], 0, "value")) : mxGetClassID(args[0]);
    const bool narrow = kind == mxSINGLE_CLASS;
    double value[8] = {0};
    double dev[8] = {0};
    double out_value[2] = {0};
    double out_dev[2] = {0};
    double grad[16] = {0};
    int32_t notes[2] = {0, 0};
    rm_stability_error_detail detail = {0};
    for (int j = 0; j < entry->inputs && j < 8; ++j) {
        read_input(args[j], kind, &value[j], &dev[j]);
    }
    const int32_t code = (narrow ? entry->p32 : entry->p64)(value, dev, out_value, out_dev,
                                                           notes, grad, &detail);
    *fault = error_detail(&detail);
    if (code != 0) {
        *result = mxCreateDoubleMatrix(0, 0, mxREAL);
        return;
    }
    mxArray *missing = mxCreateStructMatrix(1, 1, 0, NULL);
    const char *fields[3] = {entry->fields[0], entry->fields[1], "unavailable"};
    const int count = entry->outputs > 1 ? 2 : 1;
    mxArray *parts[2] = {NULL, NULL};
    for (int o = 0; o < count; ++o) {
        parts[o] = measured(narrow, out_value[o], out_dev[o], &grad[(size_t)o * (size_t)entry->inputs], entry->inputs);
        if (notes[o] % 256 == RM_STABILITY_NOTE_UNAVAILABLE) {
            mxAddField(missing, entry->fields[o]);
            mxSetField(missing, 0, entry->fields[o], mxCreateString(rm_stability_note_text(notes[o])));
        }
    }
    if (count == 1) {
        const char *single[4] = {"value", "std_dev", "gradient", "unavailable"};
        *result = mxCreateStructMatrix(1, 1, 4, single);
        for (int j = 0; j < 3; ++j) {
            mxSetField(*result, 0, single[j], mxDuplicateArray(mxGetFieldByNumber(parts[0], 0, j)));
        }
        mxDestroyArray(parts[0]);
    } else {
        *result = mxCreateStructMatrix(1, 1, 3, fields);
        mxSetFieldByNumber(*result, 0, 0, parts[0]);
        mxSetFieldByNumber(*result, 0, 1, parts[1]);
    }
    mxSetField(*result, 0, "unavailable", missing);
    for (int o = 0; o < count; ++o) {
        if (notes[o] % 256 == RM_STABILITY_NOTE_NEAR_LIMIT) {
            warn_limit(entry, notes[o]);
        }
    }
}

static void dispatch(const binding *entry, int nlhs, mxArray *plhs[], int nrhs,
                     const mxArray *prhs[]) {
    if (nrhs - 1 != entry->inputs) {
        invalid("Wrong argument count");
    }
    mxArray *fault = NULL;
    if (has_record(entry, &prhs[1])) {
        evaluate_record(entry, &plhs[0], &fault, &prhs[1]);
    } else {
        evaluate(entry, &plhs[0], &fault, &prhs[1]);
    }
    if (nlhs > 1) {
        plhs[1] = fault;
    } else {
        mxDestroyArray(fault);
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nrhs < 1 || nlhs > 2 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        invalid("Expected a function name and at most two outputs");
    }
    if (strcmp(name, "version") == 0 && nrhs == 1) {
        plhs[0] = mxCreateString(rm_stability_version());
        return;
    }
    if (strcmp(name, "functions") == 0 && nrhs == 1) {
        const mwSize count = sizeof(bindings) / sizeof(bindings[0]);
        plhs[0] = mxCreateCellMatrix(count, 1);
        for (mwIndex i = 0; i < count; ++i) {
            mxSetCell(plhs[0], i, mxCreateString(bindings[i].name));
        }
        return;
    }
    for (size_t i = 0; i < sizeof(bindings) / sizeof(bindings[0]); ++i) {
        if (strcmp(name, bindings[i].name) == 0) {
            dispatch(&bindings[i], nlhs, plhs, nrhs, prhs);
            return;
        }
    }
    invalid("Unknown function");
}
