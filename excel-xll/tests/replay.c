/* Included by harness.c: the gate builds one harness translation unit. */
#include <stdlib.h>

enum Shape { TWO, THREE, FIVE, MOVING_AT, MOVING, SEARCH, ENDS, CONT_AT, CONT_EXT };
#define UDF(name, id, shape, help) {#name, shape},
static const struct { const char *name; enum Shape shape; } replay_rows[] = {
#include "udf_list.h"
};
#undef UDF
static XLOPER12 multi(XLOPER12 *cells, const double *values, size_t n) {
    for (size_t j = 0; j < n; ++j) { cells[j].xltype = xltypeNum; cells[j].val.num = values[j]; }
    XLOPER12 value = {.val.array = {cells, 1, (int32_t)n}, .xltype = xltypeMulti}; return value;
}
#define PARAMETERS(...) __VA_ARGS__
#define CALL(signature, arguments) { XLOPER12 *(*fn)(PARAMETERS signature); \
    memcpy((void *)&fn, (const void *)&address, sizeof fn); return fn arguments; }
static XLOPER12 *invoke_train(FARPROC address, enum Shape shape, const double *a, size_t n) {
    static XLOPER12 cells[2][256]; static XLOPER12 v[2];
        const size_t k = shape == MOVING ? 1u : 2u;
        if (n < k + 2 || !(a[k] >= 0 && a[k] <= 256 && a[k + 1] >= 0 && a[k + 1] <= 256)) { return NULL; }
        const size_t na = (size_t)a[k]; const size_t ns = (size_t)a[k + 1];
        if (a[k] != (double)na || a[k + 1] != (double)ns || n != k + 2 + na + ns) { return NULL; }
        v[0] = multi(cells[0], a + k + 2, na); v[1] = multi(cells[1], a + k + 2 + na, ns);
        if (shape == MOVING) { CALL((double, XLOPER12 *, XLOPER12 *), (a[0], &v[0], &v[1])); }
        CALL((double, double, XLOPER12 *, XLOPER12 *), (a[0], a[1], &v[0], &v[1]));
}
static XLOPER12 *invoke_continuous(FARPROC address, enum Shape shape, const double *a, size_t n) {
    static XLOPER12 cells[64];
    static XLOPER12 spans;
    if (n == 0 || !(a[0] >= 0 && a[0] <= 16)) { return NULL; }
    const size_t count = (size_t)a[0]; const size_t k = 1 + 4 * count;
    static const size_t tails[] = {0, 4, 2};
    const size_t tail = tails[shape - ENDS];
    if (a[0] != (double)count || n != k + tail) { return NULL; }
    spans = multi(cells, a + 1, 4 * count);
    if (shape == ENDS) { CALL((XLOPER12 *), (&spans)); }
    if (shape == CONT_EXT) { CALL((XLOPER12 *, double, double), (&spans, a[k], a[k + 1])); }
    CALL((XLOPER12 *, double, double, double, double), (&spans, a[k], a[k + 1], a[k + 2], a[k + 3]));
}
static XLOPER12 *invoke(HMODULE dll, const char *name, enum Shape shape, const double *a, size_t n) {
    char proc[96]; (void)snprintf(proc, sizeof proc, "xll_%s", name);
    FARPROC address = symbol(dll, proc); if (address == NULL) { return NULL; }
    static const size_t scalar_counts[] = {2, 3, 5};
    if (n > 256) { return NULL; }
    if (shape <= FIVE && n != scalar_counts[shape]) { return NULL; }
    if (shape == TWO) { CALL((double, double), (a[0], a[1])); }
    if (shape == THREE) { CALL((double, double, double), (a[0], a[1], a[2])); }
    if (shape == FIVE) { CALL((double, double, double, double, double), (a[0], a[1], a[2], a[3], a[4])); }
    if (shape == MOVING || shape == MOVING_AT) { return invoke_train(address, shape, a, n); }
    if (shape == SEARCH) {
        static XLOPER12 cells[2][256]; static XLOPER12 v[2];
        if (n < 8 || a[7] != (double)(n - 8)) { return NULL; }
        v[0] = multi(cells[0], a, 5); v[1] = multi(cells[1], a + 8, n - 8);
        CALL((XLOPER12 *, double, double, XLOPER12 *), (&v[0], a[5], a[6], &v[1]));
    }
    return invoke_continuous(address, shape, a, n);
}
#undef CALL
static unsigned hex_digit(unsigned char c) {
    if (c >= '0' && c <= '9') { return (unsigned)(c - '0'); }
    if (c >= 'a' && c <= 'f') { return (unsigned)(c - 'a') + 10; }
    if (c >= 'A' && c <= 'F') { return (unsigned)(c - 'A') + 10; }
    return 16;
}
/* A dash means no values; every other field is a complete list of f64 bits. */
static size_t unhex(const char *text, double *values) {
    if (strcmp(text, "-") == 0) { return 0; }
    size_t n = 0;
    for (;;) {
        uint64_t bits = 0;
        for (size_t j = 0; j < 16; ++j) {
            const unsigned digit = hex_digit((unsigned char)*text);
            if (digit == 16) { return 257; }
            bits = (bits << 4) | digit; ++text;
        }
        if (n == 256) { return 257; }
        memcpy(&values[n++], &bits, sizeof bits);
        if (*text == '\0') { return n; }
        if (*text++ != ',') { return 257; }
    }
}
static int same_bits(double a, double b) {
    uint64_t x = 0; uint64_t y = 0;
    memcpy((void *)&x, (const void *)&a, sizeof x); memcpy((void *)&y, (const void *)&b, sizeof y); return x == y;
}
static int replay_equal(const XLOPER12 *got, int status, const double *expected, size_t n) {
    if (got == NULL) { return 0; }
    if (status != 0) { const int32_t kind = rm_beams_error_kind(status);
        return got->xltype == xltypeErr && got->val.err ==
            (kind == RM_BEAMS_INVALID_INPUT || kind == RM_BEAMS_NO_VALUE ? xlerrNum : xlerrValue); }
    if (got->xltype == xltypeNum) { return n == 1 && same_bits(got->val.num, expected[0]); }
    if (got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != (int32_t)n) { return 0; }
    for (size_t j = 0; j < n; ++j) { const XLOPER12 *cell = &got->val.array.lparray[j];
        if (cell->xltype != xltypeNum || !same_bits(cell->val.num, expected[j])) { return 0; } }
    return 1;
}
static int split_fields(char *line, char **fields) {
    fields[0] = line;
    for (size_t j = 1; j < 9; ++j) {
        fields[j] = strchr(fields[j - 1], '\t'); if (fields[j] == NULL) { return 0; } *fields[j]++ = '\0';
    }
    return strcmp(fields[0], "R") == 0;
}
static void replay(HMODULE dll, const char *path) {
    FILE *input = fopen(path, "r"); if (input == NULL) { (void)fprintf(stderr, "Missing results file: %s\n", path); check(0); return; }
    char line[32768]; unsigned total = 0; unsigned replayed = 0; unsigned skipped = 0; unsigned differences = 0; unsigned end = 0;
    while (fgets(line, sizeof line, input) != NULL) {
        if (strncmp(line, "END ", 4) == 0) { end = (unsigned)strtoul(line + 4, NULL, 10); continue; }
        char *fields[9] = {0};
        if (!split_fields(line, fields)) { check(0); continue; }
        ++total; if (strcmp(fields[1], "f64") != 0) { continue; }
        size_t row = 0; while (row < sizeof replay_rows / sizeof replay_rows[0] && strcmp(fields[2], replay_rows[row].name) != 0) { ++row; }
        if (row == sizeof replay_rows / sizeof replay_rows[0]) { ++skipped; continue; }
        double a[256] = {0}; double expected[256] = {0};
        const size_t na = unhex(fields[5], a); const size_t ne = unhex(fields[7], expected); ++replayed;
        const int ok = na <= 256 && ne <= 256 && replay_equal(invoke(dll, fields[2], replay_rows[row].shape, a, na), (int)strtol(fields[6], NULL, 10), expected, ne);
        if (!ok && ++differences <= 10) { (void)fprintf(stderr, "Replay differs: %s %s case %s\n", fields[2], fields[3], fields[4]); }
    }
    check(ferror(input) == 0); check(fclose(input) == 0); check(total == end && total != 0 && replayed != 0); check(differences == 0);
    (void)printf("XLL replay: %u f64 rows, %u unregistered f64 rows, %u total R lines, %u differences\n", replayed, skipped, total, differences);
}
