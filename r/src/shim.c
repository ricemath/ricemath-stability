/* The .Call shim of the R package: it loads the C library of capi/ at run time and calls its
 * functions by name. The call table is in table.h; the header is capi/include/ricemath_stability.h. */
#include <dlfcn.h>
#include <string.h>
#include <R.h>
#include <Rinternals.h>
#include "ricemath_stability.h"

typedef struct {
    const char *name;
    int nin;
    int nout;
    void *f64;
    void *f32;
} rm_entry;

#include "table.h"
#include "dispatch.h"

#define RM_COUNT (sizeof rm_table / sizeof rm_table[0])

static void *rm_handle = NULL;
static const char *(*rm_version_fn)(void) = NULL;

static void *symbol(const char *name, const char *suffix) {
    char buf[160];
    if (strlen(name) + strlen(suffix) + 16 >= sizeof buf) {
        return NULL;
    }
    strcpy(buf, "rm_stability_");
    strcat(buf, name);
    strcat(buf, suffix);
    return dlsym(rm_handle, buf);
}

SEXP rm_load(SEXP path) {
    if (TYPEOF(path) != STRSXP || LENGTH(path) != 1) {
        Rf_error("path must be one string");
    }
    void *handle = dlopen(CHAR(STRING_ELT(path, 0)), RTLD_NOW | RTLD_LOCAL);
    if (handle == NULL) {
        Rf_error("cannot load the library of the C interface: %s", dlerror());
    }
    rm_handle = handle;
    for (size_t k = 0; k < RM_COUNT; k++) {
        rm_table[k].f64 = symbol(rm_table[k].name, "");
        rm_table[k].f32 = symbol(rm_table[k].name, "_f32");
        if (rm_table[k].f64 == NULL || rm_table[k].f32 == NULL) {
            rm_handle = NULL;
            Rf_error("the library of the C interface has no function %s", rm_table[k].name);
        }
    }
    *(void **)(&rm_version_fn) = dlsym(rm_handle, "rm_stability_version");
    return Rf_ScalarLogical(1);
}

SEXP rm_version(void) {
    if (rm_handle == NULL || rm_version_fn == NULL) {
        Rf_error("the library of the C interface is not loaded");
    }
    return Rf_mkString(rm_version_fn());
}

SEXP rm_call(SEXP name, SEXP precision, SEXP args) {
    if (rm_handle == NULL) {
        Rf_error("the library of the C interface is not loaded");
    }
    if (TYPEOF(name) != STRSXP || LENGTH(name) != 1 || TYPEOF(precision) != STRSXP ||
        LENGTH(precision) != 1 || TYPEOF(args) != REALSXP) {
        Rf_error("bad call");
    }
    const char *wanted = CHAR(STRING_ELT(name, 0));
    int single = strcmp(CHAR(STRING_ELT(precision, 0)), "f32") == 0;
    for (size_t k = 0; k < RM_COUNT; k++) {
        if (strcmp(rm_table[k].name, wanted) != 0) {
            continue;
        }
        if (LENGTH(args) != rm_table[k].nin) {
            Rf_error("%s needs %d numbers", wanted, rm_table[k].nin);
        }
        rm_stability_error_detail detail;
        memset(&detail, 0, sizeof detail);
        double out64[2] = {0, 0};
        float out32[2] = {0, 0};
        int32_t code;
        if (single) {
            code = call32(rm_table[k].f32, rm_table[k].nin, rm_table[k].nout, REAL(args), out32, &detail);
        } else {
            code = call64(rm_table[k].f64, rm_table[k].nin, rm_table[k].nout, REAL(args), out64, &detail);
        }
        SEXP values = PROTECT(Rf_allocVector(REALSXP, rm_table[k].nout));
        for (int j = 0; j < rm_table[k].nout; j++) {
            REAL(values)[j] = single ? (double)out32[j] : out64[j];
        }
        SEXP result = PROTECT(Rf_allocVector(VECSXP, 4));
        SET_VECTOR_ELT(result, 0, Rf_ScalarInteger((int)(code & 255)));
        detail.field[sizeof detail.field - 1] = '\0';
        detail.reason[sizeof detail.reason - 1] = '\0';
        SET_VECTOR_ELT(result, 1, Rf_mkString(detail.field));
        SET_VECTOR_ELT(result, 2, Rf_mkString(detail.reason));
        SET_VECTOR_ELT(result, 3, values);
        UNPROTECT(2);
        return result;
    }
    Rf_error("unknown function %s", wanted);
    return R_NilValue;
}

static const R_CallMethodDef call_methods[] = {
    {"rm_load", (DL_FUNC)&rm_load, 1},
    {"rm_version", (DL_FUNC)&rm_version, 0},
    {"rm_call", (DL_FUNC)&rm_call, 3},
    {NULL, NULL, 0}};

void R_init_ricemathstability(DllInfo *info) {
    R_registerRoutines(info, NULL, call_methods, NULL, NULL);
    R_useDynamicSymbols(info, FALSE);
}
