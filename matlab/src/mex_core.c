/* Stateless MEX bridge. Copyright (c) 2026 Kevin J. Rice. */
#include <stdbool.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_stability.h"

typedef int32_t (*calculation)(const double *, double *, rm_stability_error_detail *);
typedef struct {
    const char *name;
    int inputs;
    int outputs;
    const char *fields[2];
    calculation f64;
    calculation f32;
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

static void evaluate(const binding *entry, mxArray **result, const mxArray **args) {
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
            char identifier[96];
            (void)snprintf(identifier, sizeof(identifier), "ricemath:stability:%s",
                           rm_stability_error_kind_name(code));
            mexErrMsgIdAndTxt(identifier, "%s: %s (steps %llu)", detail.field,
                              detail.reason, (unsigned long long)detail.found);
        }
        for (int j = 0; j < entry->outputs && j < 2; ++j) {
            store(outputs[j], i, values[j]);
        }
    }
    *result = outputs[0];
    if (entry->outputs > 1) {
        const char *fields[2] = {entry->fields[0], entry->fields[1]};
        *result = mxCreateStructMatrix(1, 1, 2, fields);
        for (int j = 0; j < entry->outputs && j < 2; ++j) {
            mxSetFieldByNumber(*result, 0, j, outputs[j]);
        }
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[]) {
    char name[96];
    if (nrhs < 1 || nlhs > 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof(name)) != 0) {
        invalid("Expected a function name and at most one output");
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
            if (nrhs - 1 != bindings[i].inputs) {
                invalid("Wrong argument count");
            }
            evaluate(&bindings[i], &plhs[0], &prhs[1]);
            return;
        }
    }
    invalid("Unknown function");
}
