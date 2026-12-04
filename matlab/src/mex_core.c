/* Scalar/array MEX gateway over the C ABI; generated adapters share one dispatch table. */
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_beams.h"
#define RM_MAX_IN 8
#define RM_MAX_FIELDS 8
#define RM_ARG_ID "ricemath:beams:argument"
typedef int32_t (*rm_call_fn)(const double *, double *, rm_beams_error_detail *);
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

static int same_dims(const mxArray *a, const mxArray *b)
{
    const mwSize nd = mxGetNumberOfDimensions(a);
    return nd == mxGetNumberOfDimensions(b) &&
        memcmp(mxGetDimensions(a), mxGetDimensions(b), (size_t)nd * sizeof(mwSize)) == 0;
}

static const mxArray *check_inputs(const rm_mex_entry *e, int nrhs, const mxArray *prhs[],
                                  int *single)
{
    if ((size_t)(nrhs - 1) != e->nin) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "%s expects %d inputs", e->name, (int)e->nin);
        return NULL;
    }
    const mxArray *shape = prhs[1];
    for (size_t j = 0; j < e->nin; j++) {
        const mxArray *a = prhs[j + 1];
        if (mxIsSparse(a) || mxIsComplex(a) || !(mxIsDouble(a) || mxIsSingle(a))) {
            mexErrMsgIdAndTxt(RM_ARG_ID, "inputs must be full real double or single arrays");
            return NULL;
        }
        *single = *single || mxIsSingle(a);
        if (mxGetNumberOfElements(a) != 1) {
            if (mxGetNumberOfElements(shape) == 1) {
                shape = a;
            } else if (!same_dims(shape, a)) {
                mexErrMsgIdAndTxt(RM_ARG_ID, "inputs must have the same size or be scalars");
                return NULL;
            }
        }
    }
    return shape;
}

static void run(const rm_mex_entry *e, const mxArray *prhs[], mxArray *plhs[],
                const mxArray *shape, int single)
{
    const size_t nout = e->nfields > 0 ? e->nfields : 1;
    mxArray *out[RM_MAX_FIELDS];
    for (size_t f = 0; f < nout; f++) {
        out[f] = mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape),
                                     single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    }
    for (size_t k = 0; k < (size_t)mxGetNumberOfElements(shape); k++) {
        double a[RM_MAX_IN], o[RM_MAX_FIELDS];
        rm_beams_error_detail d;
        for (size_t j = 0; j < e->nin; j++) {
            const mxArray *arg = prhs[j + 1];
            const size_t index = mxGetNumberOfElements(arg) == 1 ? 0 : k;
            a[j] = mxIsSingle(arg) ? (double)((const float *)mxGetData(arg))[index]
                                    : mxGetPr(arg)[index];
        }
        const int32_t rc = (single ? e->call32 : e->call64)(a, o, &d);
        if (rc != 0) {
            char id[64];
            (void)snprintf(id, sizeof id, "ricemath:beams:%.40s", rm_beams_error_kind_name(rc));
            mexErrMsgIdAndTxt(id, "%s: %s", d.field, d.reason);
            return;
        }
        for (size_t f = 0; f < nout; f++) {
            if (single) {
                ((float *)mxGetData(out[f]))[k] = (float)o[f];
            } else {
                mxGetPr(out[f])[k] = o[f];
            }
        }
    }
    if (e->nfields == 0) {
        plhs[0] = out[0];
    } else {
        const char *names[RM_MAX_FIELDS];
        for (size_t f = 0; f < e->nfields; f++) {
            names[f] = e->fields[f];
        }
        plhs[0] = mxCreateStructMatrix(1, 1, (int)e->nfields, names);
        for (size_t f = 0; f < e->nfields; f++) {
            mxSetFieldByNumber(plhs[0], 0, (int)f, out[f]);
        }
    }
}

void mexFunction(int nlhs, mxArray *plhs[], int nrhs, const mxArray *prhs[])
{
    char name[128];
    if (nlhs > 1 || nrhs < 1 || !mxIsChar(prhs[0]) ||
        mxGetString(prhs[0], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "expected a function name and at most one output");
        return;
    }
    if (strcmp(name, "version") == 0) {
        plhs[0] = mxCreateString(rm_beams_version());
        return;
    }
    if (strcmp(name, "functions") == 0) {
        plhs[0] = mxCreateCellMatrix((mwSize)RM_TABLE_SIZE, 1);
        for (size_t k = 0; k < RM_TABLE_SIZE; k++) {
            mxSetCell(plhs[0], (mwIndex)k, mxCreateString(rm_mex_table[k].name));
        }
        return;
    }
    for (size_t k = 0; k < RM_TABLE_SIZE; k++) {
        const rm_mex_entry *e = &rm_mex_table[k];
        if (strcmp(name, e->name) == 0) {
            int single = 0;
            const mxArray *shape = check_inputs(e, nrhs, prhs, &single);
            if (shape != NULL) {
                run(e, prhs, plhs, shape, single);
            }
            return;
        }
    }
    mexErrMsgIdAndTxt(RM_ARG_ID, "unknown function %s", name);
}
