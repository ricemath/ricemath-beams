/* Scalar/array MEX gateway over the C ABI; generated adapters share one dispatch table. */
#include <stdint.h>
#include <math.h>
#include <stdio.h>
#include <string.h>
#include "mex.h"
#include "ricemath_beams.h"
#define RM_MAX_IN 8
#define RM_MAX_FIELDS 8
#define RM_ARG_ID "ricemath:beams:argument"
typedef int32_t (*rm_call_fn)(const mxArray *const *, size_t, double *, rm_beams_error_detail *);
typedef struct rm_mex_entry {
    const char *name;
    size_t nin;
    size_t nfields;
    const char *fields[RM_MAX_FIELDS];
    rm_call_fn call64;
    rm_call_fn call32;
    int mode;
} rm_mex_entry;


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
    }
    const mxArray *shape = prhs[1];
    for (size_t j = 0; j < e->nin; j++) {
        const mxArray *a = prhs[j + 1];
        if (mxIsSparse(a) || mxIsComplex(a) || !(mxIsDouble(a) || mxIsSingle(a))) {
            mexErrMsgIdAndTxt(RM_ARG_ID, "inputs must be full real double or single arrays");
        }
        *single = *single || mxIsSingle(a);
        if (!e->mode && mxGetNumberOfElements(a) != 1) {
            if (mxGetNumberOfElements(shape) == 1) {
                shape = a;
            } else if (!same_dims(shape, a)) {
                mexErrMsgIdAndTxt(RM_ARG_ID, "inputs must have the same size or be scalars");
            }
        }
    }
    return shape;
}
static double value_at(const mxArray *a, size_t k)
{
    const size_t index = mxGetNumberOfElements(a) == 1 ? 0 : k;
    return mxIsSingle(a) ? (double)((const float *)mxGetData(a))[index] : mxGetPr(a)[index];
}
static size_t vector_size(const mxArray *a)
{
    if (mxGetNumberOfDimensions(a) != 2 ||
        (mxGetNumberOfElements(a) > 0 && mxGetM(a) != 1 && mxGetN(a) != 1)) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "slice input must be a real vector");
    }
    return mxGetNumberOfElements(a);
}
static void require_size(const mxArray *a, size_t n)
{
    if (vector_size(a) != n) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "wrong argument length");
    }
}
static double scalar_value(const mxArray *a)
{
    require_size(a, 1);
    return value_at(a, 0);
}
static size_t integer_element(const mxArray *a, size_t q, size_t limit)
{
    const double v = value_at(a, q);
    if (!isfinite(v) || v < 0 || v >= (double)limit || floor(v) != v) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "index or kind must be a nonnegative integer in range");
    }
    return (size_t)v;
}
static size_t integer_value(const mxArray *a, size_t limit)
{
    require_size(a, 1);
    return integer_element(a, 0, limit);
}
static size_t matrix_rows(const mxArray *a, size_t columns, size_t limit)
{
    if (mxGetNumberOfDimensions(a) != 2 || mxGetN(a) != columns || mxGetM(a) > limit) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "wrong record matrix size");
    }
    return mxGetM(a);
}
#include "ricemath_beams_mex_table.h"
#define RM_TABLE_SIZE (sizeof rm_mex_table / sizeof rm_mex_table[0])
static void check_status(int32_t rc, const rm_beams_error_detail *d)
{
    if (rc != 0) {
        char id[64];
        (void)snprintf(id, sizeof id, "ricemath:beams:%.40s", rm_beams_error_kind_name(rc));
        mexErrMsgIdAndTxt(id, "%s: %s", d->field, d->reason);
    }
}
static void store(mxArray *out, size_t k, double value, int single)
{
    if (single) {
        ((float *)mxGetData(out))[k] = (float)value;
    } else {
        mxGetPr(out)[k] = value;
    }
}
static void run(const rm_mex_entry *e, const mxArray *prhs[], mxArray *plhs[],
                const mxArray *shape, int single)
{
    const size_t nout = e->nfields > 0 ? e->nfields : 1;
    const mxClassID cls = single ? mxSINGLE_CLASS : mxDOUBLE_CLASS;
    const rm_call_fn call = single ? e->call32 : e->call64;
    mxArray *out[RM_MAX_FIELDS];
    double o[16 * RM_MAX_FIELDS];
    rm_beams_error_detail d;
    size_t count = mxGetNumberOfElements(shape);
    if (e->mode) {
        count = e->mode == 2 ? mxGetM(prhs[1]) : 1;
        check_status(call(prhs + 1, 0, o, &d), &d);
    }
    for (size_t f = 0; f < nout; f++) {
        out[f] = e->mode ? mxCreateNumericMatrix((mwSize)count, 1, cls, mxREAL) :
            mxCreateNumericArray(mxGetNumberOfDimensions(shape), mxGetDimensions(shape), cls, mxREAL);
    }
    for (size_t k = 0; k < count; k++) {
        if (!e->mode) {
            check_status(call(prhs + 1, k, o, &d), &d);
        }
        const size_t offset = e->mode ? k * nout : 0;
        for (size_t f = 0; f < nout; f++) {
            store(out[f], k, o[offset + f], single);
        }
    }
    if (e->nfields == 0) {
        plhs[0] = out[0];
        return;
    }
    plhs[0] = mxCreateStructMatrix(1, 1, 0, NULL);
    for (size_t f = 0; f < e->nfields; f++) {
        (void)mxAddField(plhs[0], e->fields[f]);
        mxSetFieldByNumber(plhs[0], 0, (int)f, out[f]);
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
            run(e, prhs, plhs, shape, single);
            return;
        }
    }
    mexErrMsgIdAndTxt(RM_ARG_ID, "unknown function %s", name);
}
