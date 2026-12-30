#ifndef EXCEL_XLL_TESTS_UNCERTAIN_H
#define EXCEL_XLL_TESTS_UNCERTAIN_H

/* Given measured reference inputs, invoking the registered UDF must preserve plain bits. */
static XLOPER12 *invoke_uncertain(HMODULE dll, const char *name, const double *a, XLOPER12 *u, size_t n) {
    char proc[96]; (void)snprintf(proc, sizeof proc, "xll_%s_u", name);
    FARPROC address = symbol(dll, proc);
    if (address == NULL) { return NULL; }
    if (n == 2) {
        XLOPER12 *(*fn)(double, double, XLOPER12 *, XLOPER12 *);
        memcpy((void *)&fn, (const void *)&address, sizeof fn);
        return fn(a[0], a[1], &u[0], &u[1]);
    }
    if (n == 3) {
        XLOPER12 *(*fn)(double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *);
        memcpy((void *)&fn, (const void *)&address, sizeof fn);
        return fn(a[0], a[1], a[2], &u[0], &u[1], &u[2]);
    }
    XLOPER12 *(*fn)(double, double, double, double, double, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *, XLOPER12 *);
    memcpy((void *)&fn, (const void *)&address, sizeof fn);
    return fn(a[0], a[1], a[2], a[3], a[4], &u[0], &u[1], &u[2], &u[3], &u[4]);
}
static size_t uncertain_numbers(char *text, double *out) {
    size_t n = 0; char *end = text;
    while (n < 5) {
        out[n++] = strtod(text, &end);
        if (*end != ',') { break; }
        text = end + 1;
    }
    return n;
}
static const XLOPER12 *uncertain_cells(const XLOPER12 *got) {
    if (got == NULL || got->xltype != xltypeMulti || got->val.array.rows != 1 || got->val.array.columns != 3) {
        check(0); return NULL;
    }
    return got->val.array.lparray;
}
static int uncertain_contains(const XLOPER12 *cell, const char *text) {
    if (cell->xltype != xltypeStr || cell->val.str == NULL) { return 0; }
    char note[256]; const size_t n = cell->val.str[0];
    if (n >= sizeof note) { return 0; }
    for (size_t j = 0; j < n; ++j) { note[j] = (char)cell->val.str[j + 1]; }
    note[n] = '\0'; return strstr(note, text) != NULL;
}
static void test_uncertain_edges(HMODULE dll) {
    double a[5] = {4, 2, 2, 21, 3}; XLOPER12 u[5] = {0};
    for (size_t j = 0; j < 5; ++j) { u[j].xltype = xltypeNil; }
    const XLOPER12 *cells = uncertain_cells(invoke_uncertain(dll, "influence_reaction_a", a, u, 2));
    if (cells != NULL) { check(cells[0].val.num == 0.5 && cells[1].val.num == 0 && equal(&cells[2], "")); }
    const double invalid[] = {-1, INFINITY, NAN};
    for (size_t j = 0; j < sizeof invalid / sizeof invalid[0]; ++j) {
        u[1].xltype = xltypeNum; u[1].val.num = invalid[j];
        cells = uncertain_cells(invoke_uncertain(dll, "influence_reaction_a", a, u, 2));
        if (cells != NULL) { check(cells[0].xltype == xltypeErr && cells[0].val.err == xlerrNum && uncertain_contains(&cells[2], "std_dev")); }
    }
    u[1].val.num = 0.1; a[1] = 0.1;
    cells = uncertain_cells(invoke_uncertain(dll, "influence_reaction_a", a, u, 2));
    if (cells != NULL) { check(cells[0].xltype == xltypeNum && uncertain_contains(&cells[2], "near_limit") && uncertain_contains(&cells[2], "load_x")); }
    a[0] = -1; u[1].val.num = 0;
    cells = uncertain_cells(invoke_uncertain(dll, "influence_reaction_a", a, u, 2));
    if (cells != NULL) { check(cells[0].xltype == xltypeErr && uncertain_contains(&cells[2], "span")); }
    a[0] = 4; a[1] = 2; u[2].xltype = xltypeNum; u[2].val.num = 0.01;
    cells = uncertain_cells(invoke_uncertain(dll, "influence_moment", a, u, 3));
    if (cells != NULL) { check(cells[0].xltype == xltypeNum && uncertain_contains(&cells[2], "near_limit") && uncertain_contains(&cells[2], "load_x - section")); }
    cells = uncertain_cells(invoke_uncertain(dll, "influence_shear", a, u, 3));
    if (cells != NULL) { check(cells[0].xltype == xltypeErr && uncertain_contains(&cells[2], "jump")); }
}
static unsigned uncertain_reference_row(HMODULE dll, char **fields) {
    double a[5] = {0}; double deviations[5] = {0};
    const size_t n = uncertain_numbers(fields[1], a);
    check(uncertain_numbers(fields[2], deviations) == n);
    XLOPER12 u[5] = {0};
    for (size_t j = 0; j < n; ++j) { u[j].xltype = xltypeNum; u[j].val.num = deviations[j]; }
    enum Shape shape = FIVE;
    if (n == 2) { shape = TWO; }
    if (n == 3) { shape = THREE; }
    const XLOPER12 *plain = invoke(dll, fields[0], shape, a, n);
    if (plain == NULL) { check(0); return 0; }
    const double nominal = plain->val.num;
    const XLOPER12 *cells = uncertain_cells(invoke_uncertain(dll, fields[0], a, u, n));
    if (cells == NULL) { return 0; }
    const double expected = strtod(fields[5], NULL);
    check(cells[0].xltype == xltypeNum && same_bits(cells[0].val.num, nominal));
    check(cells[1].xltype == xltypeNum && fabs(cells[1].val.num - expected) <= 1e-9 * expected);
    check(equal(&cells[2], ""));
    for (size_t j = 0; j < n; ++j) { u[j].val.num = 0; }
    cells = uncertain_cells(invoke_uncertain(dll, fields[0], a, u, n));
    if (cells == NULL) { return 0; }
    check(same_bits(cells[0].val.num, nominal) && cells[1].val.num == 0 && equal(&cells[2], ""));
    return 1;
}
static int uncertain_fields(char *line, char **fields) {
    fields[0] = line;
    for (size_t j = 1; j < 6; ++j) {
        fields[j] = strchr(fields[j - 1], '\t');
        if (fields[j] == NULL) { return 0; }
        *fields[j]++ = '\0';
    }
    return 1;
}
static void test_uncertain(HMODULE dll) {
    FILE *input = fopen("tests/data/uncertain_reference.tsv", "r");
    if (input == NULL) { check(0); return; }
    char line[4096]; unsigned count = 0;
    while (fgets(line, sizeof line, input) != NULL) {
        if (strncmp(line, "influence_", 10) != 0) { continue; }
        char *fields[6] = {0};
        if (!uncertain_fields(line, fields)) { check(0); continue; }
        if (strcmp(fields[3], "none") == 0) { count += uncertain_reference_row(dll, fields); }
    }
    (void)fclose(input); check(count == 30); test_uncertain_edges(dll);
    (void)printf("XLL uncertainty: %u reference rows and exact, invalid, limit and seam inputs\n", count);
}
#endif
