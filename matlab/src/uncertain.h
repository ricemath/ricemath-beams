/* Independent scalar uncertainty calls over the optional C ABI. */
typedef int32_t (*rm_uncertain_fn)(uint32_t, size_t, const double *, const double *,
                                  double *, double *, int32_t *, double *, rm_beams_error_detail *);
typedef struct rm_uncertain_entry {
    const char *name;
    size_t nin;
    size_t nout;
    const char *fields[4];
    rm_uncertain_fn call64;
    rm_uncertain_fn call32;
} rm_uncertain_entry;
#include "ricemath_beams_uncertain_table.h"
static mxArray *uncertain_scalar(double v, int single)
{
    mxArray *r = mxCreateNumericMatrix(1, 1, single ? mxSINGLE_CLASS : mxDOUBLE_CLASS, mxREAL);
    store(r, 0, v, single);
    return r;
}
static void run_uncertain(int nrhs, const mxArray *prhs[], mxArray *plhs[])
{
    char name[80];
    if (nrhs != 6 || !mxIsChar(prhs[1]) || mxGetString(prhs[1], name, sizeof name) != 0) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "invalid uncertainty call");
    }
    for (size_t k = 2; k < 6; k++) {
        if (!mxIsDouble(prhs[k]) || mxIsSparse(prhs[k]) || mxIsComplex(prhs[k])) {
            mexErrMsgIdAndTxt(RM_ARG_ID, "uncertainty protocol needs full real double arrays");
        }
    }
    const uint32_t kind = (uint32_t)integer_value(prhs[2], UINT32_MAX);
    const size_t n = vector_size(prhs[3]);
    require_size(prhs[4], n);
    if (n < 2 || n > 6 || !mxIsDouble(prhs[3]) || !mxIsDouble(prhs[4])) {
        mexErrMsgIdAndTxt(RM_ARG_ID, "uncertain inputs must be scalar measured numbers");
    }
    const size_t counts[] = {3, 2, 4, 2, 3, 3, 3, 2, 2, 4, 2, 3, 2, 3, 2, 3, 3};
    for (size_t j = 0; j < sizeof rm_uncertain_table / sizeof rm_uncertain_table[0]; j++) {
        const rm_uncertain_entry *e = &rm_uncertain_table[j];
        if (strcmp(name, e->name) != 0) { continue; }
        const size_t extra = strcmp(name, "at") == 0 ? 3 : strcmp(name, "extremes") == 0 ? 2 : 0;
        if ((e->nin && n != e->nin) || (!e->nin && (kind > 16 || n != counts[kind] + extra))) {
            mexErrMsgIdAndTxt(RM_ARG_ID, "wrong uncertain argument count");
        }
        double v[4], u[4], g[24];
        int32_t notes[4];
        rm_beams_error_detail d;
        const int single = integer_value(prhs[5], 2) != 0;
        const rm_uncertain_fn call = single ? e->call32 : e->call64;
        const int32_t rc = call(kind, n, mxGetPr(prhs[3]), mxGetPr(prhs[4]), v, u, notes, g, &d);
        if (rc != 0) {
            plhs[0] = mxCreateDoubleMatrix(0, 0, mxREAL);
            mxDestroyArray(plhs[1]);
            plhs[1] = error_detail(rc, &d);
            return;
        }
        const char *fields[] = {"value", "std_dev", "gradient"};
        mxArray *unavailable = mxCreateStructMatrix(1, 1, 0, NULL);
        plhs[0] = e->nout == 1 ? mxCreateStructMatrix(1, 1, 0, NULL) :
            mxCreateStructMatrix(1, 1, 0, NULL);
        for (size_t k = 0; k < e->nout; k++) {
            mxArray *r = e->nout == 1 ? plhs[0] : mxCreateStructMatrix(1, 1, 3, fields);
            if ((notes[k] & 255) == 2) {
                (void)mxAddField(unavailable, e->fields[k]);
                mxSetField(unavailable, 0, e->fields[k], mxCreateString("jump near input"));
                mxDestroyArray(r);
                r = mxCreateDoubleScalar(mxGetNaN());
            } else {
                if (e->nout == 1) { for (size_t f = 0; f < 3; f++) { (void)mxAddField(r, fields[f]); } }
                mxSetField(r, 0, "value", uncertain_scalar(v[k], single));
                mxSetField(r, 0, "std_dev", uncertain_scalar(u[k], single));
                mxArray *gradient = mxCreateDoubleMatrix(1, (mwSize)n, mxREAL);
                memcpy(mxGetPr(gradient), g + k*n, n * sizeof(double));
                mxSetField(r, 0, "gradient", gradient);
            }
            if (e->nout > 1) { (void)mxAddField(plhs[0], e->fields[k]); mxSetField(plhs[0], 0, e->fields[k], r); }
        }
        (void)mxAddField(plhs[0], "notes");
        mxArray *note_values = mxCreateDoubleMatrix(1, (mwSize)e->nout, mxREAL);
        for (size_t k = 0; k < e->nout; k++) { mxGetPr(note_values)[k] = (double)notes[k]; }
        mxSetField(plhs[0], 0, "notes", note_values);
        (void)mxAddField(plhs[0], "unavailable");
        mxSetField(plhs[0], 0, "unavailable", unavailable);
        return;
    }
    mexErrMsgIdAndTxt(RM_ARG_ID, "function has no uncertain form");
}
