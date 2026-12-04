/*
 * mex_core.c: the MEX gateway of ricemath.beams over the C library (one translation unit).
 * Call: ricemath_beams_mex(name, inputs...). Commands: 'version', 'functions'.
 * Real arrays in; scalars broadcast; the shape of the non-scalar input is kept.
 * Any single input selects the _f32 export and gives single. A C status raises
 * ricemath:beams:<kind name> with the detail text.
 */
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>

#include "mex.h"
#include "ricemath_beams.h"

#define RM_MAX_IN 8
#define RM_MAX_FIELDS 8
#define RM_ARG_ID "ricemath:beams:argument"

typedef int32_t (*rm_call_fn)(const double *a, double *o, rm_beams_error_detail *d);

typedef struct rm_mex_entry {
    const char *name;
    size_t nin;
    size_t nfields;
    const char *fields[RM_MAX_FIELDS];
    rm_call_fn call64;
    rm_call_fn call32;
} rm_mex_entry;

#include "ricemath_beams_mex_table.h"

#define RM_TABLE_SIZE (sizeof rm_mex_table / sizeof rm_mex_table[0])

static const rm_mex_entry *find_entry(const char *name)
{
    for (size_t k = 0; k < RM_TABLE_SIZE; k++) {
        if (strcmp(rm_mex_table[k].name, name) == 0) {
            return &rm_mex_table[k];
        }
    }
    return NULL;
}

static void command_functions(mxArray *plhs[])
{
    mxArray *cell = mxCreateCellMatrix((mwSize)RM_TABLE_SIZE, 1);
    for (size_t k = 0; k < RM_TABLE_SIZE; k++) {
        mxSetCell(cell, (mwIndex)k, mxCreateString(rm_mex_table[k].name));
    }
    plhs[0] = cell;
}

static double value_at(const mxArray *a, size_t k)
{
    if (mxIsSingle(a)) {
        const float *p = (const float *)mxGetData(a);
        return (double)p[k];
    }
    return mxGetPr(a)[k];
}

static int same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    if (nd != mxGetNumberOfDimensions(b)) {
        return 0;
    }
    return memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

/* Checks the inputs; sets *single and *shape (the first non-scalar input, else the first). */
static int check_inputs(const rm_mex_entry *e, int nrhs, const mxArray *prhs[], int *single,
                        const mxArray **shape)
{
    if ((size_t)(nrhs - 1) != e->nin) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "%s expects %d inputs", e->name, (int)e->nin);
        return 0;
    }
    *single = 0;
    *shape = (e->nin > 0) ? prhs[1] : NULL;
    for (size_t j = 0; j < e->nin; j++) {
        const mxArray *a = prhs[j + 1];
        if (mxIsComplex(a) || !(mxIsDouble(a) || mxIsSingle(a))) {
            mexErrMsgIdAndTxt(RM_ARG_ID, "input %d of %s must be a real double or single array",
                              (int)(j + 1), e->name);
            return 0;
        }
        *single = *single || mxIsSingle(a);
        if (mxGetNumberOfElements(a) == 1) {
            continue;
        }
        if (mxGetNumberOfElements(*shape) == 1) {
            *shape = a;
        } else if (!same_dims(*shape, a)) {
            mexErrMsgIdAndTxt(RM_ARG_ID, "inputs of %s must have the same size or be scalars",
                              e->name);
            return 0;
        }
    }
    return 1;
}

static void raise_status(int32_t rc, const rm_beams_error_detail *d)
{
    char id[64];
    (void)snprintf(id, sizeof id, "ricemath:beams:%.40s", rm_beams_error_kind_name(rc));
    mexErrMsgIdAndTxt(id, "%s: %s", d->field, d->reason);
}

static void store(void *data, int single, size_t k, double v)
{
    if (single) {
        ((float *)data)[k] = (float)v;
    } else {
        ((double *)data)[k] = v;
    }
}

static void run(const rm_mex_entry *e, const mxArray *prhs[], int single, const mxArray *shape,
                mxArray *plhs[])
{
    const size_t n = mxGetNumberOfElements(shape);
    const size_t nout = (e->nfields > 0) ? e->nfields : 1;
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    mxArray *out[RM_MAX_FIELDS];
    for (size_t f = 0; f < nout; f++) {
        out[f] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), cls,
                                      mxREAL);
    }
    for (size_t k = 0; k < n; k++) {
        double a[RM_MAX_IN];
        double o[RM_MAX_FIELDS];
        rm_beams_error_detail d;
        memset(&d, 0, sizeof d);
        for (size_t j = 0; j < e->nin; j++) {
            const mxArray *arg = prhs[j + 1];
            a[j] = value_at(arg, (mxGetNumberOfElements(arg) == 1) ? 0 : k);
        }
        const int32_t rc = (single ? e->call32 : e->call64)(a, o, &d);
        if (rc != 0) {
            raise_status(rc, &d);
            return;
        }
        for (size_t f = 0; f < nout; f++) {
            store(mxGetData(out[f]), single, k, o[f]);
        }
    }
    if (e->nfields == 0) {
        plhs[0] = out[0];
        return;
    }
    const char *names[RM_MAX_FIELDS];
    for (size_t f = 0; f < e->nfields; f++) {
        names[f] = e->fields[f];
    }
    mxArray *result = mxCreateStructMatrix(1, 1, (int)e->nfields, names);
    for (size_t f = 0; f < e->nfields; f++) {
        mxSetFieldByNumber(result, 0, (int)f, out[f]);
    }
    plhs[0] = result;
}

static void dispatch(const char *name, int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_beams_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        command_functions(plhs);
        return;
    }
    const rm_mex_entry *e = find_entry(name);
    if (e == NULL) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "unknown function %s", name);
        return;
    }
    int single = 0;
    const mxArray *shape = NULL;
    if (check_inputs(e, nrhs, prhs, &single, &shape) && shape != NULL) {
        run(e, prhs, single, shape, plhs);
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    (void)nlhs;
    if (nrhs < 1 || !mxIsChar(prhs[0])) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "the first argument must be a function name");
        return;
    }
    char *name = mxArrayToString(prhs[0]);
    if (name == NULL) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "the function name could not be read");
        return;
    }
    dispatch(name, nrhs, prhs, plhs);
    mxFree(name);
}
