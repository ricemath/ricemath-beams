#ifndef EXCEL_XLL_TESTS_DOCS_H
#define EXCEL_XLL_TESTS_DOCS_H

/* Included by harness.c so the gate compiles and lints the document checks. */
#include <stdio.h>
#include <string.h>
#include "xll_abi.h"
#include <libloaderapi.h>

#define DOC_CAPACITY 65536
#define EXAMPLE_COUNT 4
#define EXAMPLE_WIDTH 160
static const char docs_marker[] = "<!-- expected output of the XLL harness example -->\n```text\n";
#define UDF(name, id, shape, help) "| `BEAMS." #id "` |",
static const char *const docs_ids[] = {
#include "udf_list.h"
};
#undef UDF

static int docs_read(const char *path, char *text, size_t capacity) {
    FILE *file = fopen(path, "r");
    if (file == NULL) { (void)fprintf(stderr, "XLL docs: cannot open %s\n", path); return 0; }
    const size_t count = fread(text, 1, capacity - 1, file);
    const int ok = ferror(file) == 0 && feof(file) != 0;
    text[count] = '\0';
    (void)fclose(file);
    if (!ok) { (void)fprintf(stderr, "XLL docs: unreadable or too large: %s\n", path); }
    return ok;
}

static int docs_names(const char *text) {
    for (size_t i = 0; i < sizeof docs_ids / sizeof docs_ids[0]; ++i) {
        if (strstr(text, docs_ids[i]) == NULL) {
            (void)fprintf(stderr, "XLL docs: missing function table row %s\n", docs_ids[i]);
            return 0;
        }
    }
    return 1;
}

static int docs_line(const char *line, const char *expected, size_t number, int report) {
    const size_t length = strcspn(line, "\n");
    if (length == strlen(expected) && strncmp(line, expected, length) == 0) { return 1; }
    if (report) {
        (void)fprintf(stderr, "XLL docs: example line %u differs\nexpected: %s\ndocument: %.*s\n",
                      (unsigned)number, expected, (int)length, line);
    }
    return 0;
}

static int docs_block(const char *text, char example[EXAMPLE_COUNT][EXAMPLE_WIDTH], int report) {
    const char *line = strstr(text, docs_marker);
    if (line == NULL) {
        if (report) { (void)fprintf(stderr, "XLL docs: missing example marker or text fence\n"); }
        return 0;
    }
    line += strlen(docs_marker);
    for (size_t i = 0; i < EXAMPLE_COUNT; ++i) {
        if (!docs_line(line, example[i], i + 1, report)) { return 0; }
        const char *next = strchr(line, '\n');
        if (next == NULL) { return 0; }
        line = next + 1;
    }
    return docs_line(line, "```", EXAMPLE_COUNT + 1, report);
}

static FARPROC docs_symbol(HMODULE dll, const char *name) {
    FARPROC address = GetProcAddress(dll, name);
    if (address == NULL) { (void)fprintf(stderr, "XLL docs: missing export %s\n", name); }
    return address;
}

static int docs_number(char *line, size_t capacity, const char *formula, const XLOPER12 *value) {
    if (value == NULL || value->xltype != xltypeNum) {
        (void)fprintf(stderr, "XLL docs: expected numeric result for %s\n", formula); return 0;
    }
    const int count = snprintf(line, capacity, "%s = %.12g", formula, value->val.num);
    return count >= 0 && (size_t)count < capacity;
}

static int docs_example(HMODULE dll, char example[EXAMPLE_COUNT][EXAMPLE_WIDTH]) {
    XLOPER12 *(*reaction)(double, double);
    XLOPER12 *(*shear)(double, double, double);
    XLOPER12 *(*moment)(double, double, double);
    FARPROC address = docs_symbol(dll, "xll_influence_reaction_a");
    memcpy((void *)&reaction, (const void *)&address, sizeof reaction);
    address = docs_symbol(dll, "xll_influence_shear");
    memcpy((void *)&shear, (const void *)&address, sizeof shear);
    address = docs_symbol(dll, "xll_influence_moment");
    memcpy((void *)&moment, (const void *)&address, sizeof moment);
    if (reaction == NULL || shear == NULL || moment == NULL) { return 0; }
    if (!docs_number(example[0], EXAMPLE_WIDTH, "BEAMS.INFLUENCE_REACTION_A(9,3)", reaction(9, 3))) { return 0; }
    if (!docs_number(example[1], EXAMPLE_WIDTH, "BEAMS.INFLUENCE_SHEAR(9,4,3)", shear(9, 4, 3))) { return 0; }
    if (!docs_number(example[2], EXAMPLE_WIDTH, "BEAMS.INFLUENCE_MOMENT(9,4,3)", moment(9, 4, 3))) { return 0; }
    const XLOPER12 *error = reaction(0, 3);
    if (error == NULL || error->xltype != xltypeErr || error->val.err != xlerrNum) {
        (void)fprintf(stderr, "XLL docs: expected #NUM! for zero span\n"); return 0;
    }
    (void)snprintf(example[3], EXAMPLE_WIDTH, "BEAMS.INFLUENCE_REACTION_A(0,3) = #NUM!");
    return 1;
}

/* Given a valid example, changing any line or its fence must fail comparison. */
static int docs_mutations(char *text, char example[EXAMPLE_COUNT][EXAMPLE_WIDTH]) {
    char *line = strstr(text, docs_marker);
    if (line == NULL) { return 0; }
    line += strlen(docs_marker);
    for (size_t i = 0; i <= EXAMPLE_COUNT; ++i) {
        const char saved = *line;
        *line = '!';
        const int accepted = docs_block(text, example, 0);
        *line = saved;
        if (accepted) { (void)fprintf(stderr, "XLL docs: mutation accepted at line %u\n", (unsigned)(i + 1)); return 0; }
        char *next = strchr(line, '\n');
        if (next == NULL) { return i == EXAMPLE_COUNT; }
        line = next + 1;
    }
    return 1;
}

static int docs_check(HMODULE dll) {
    char text[DOC_CAPACITY];
    char example[EXAMPLE_COUNT][EXAMPLE_WIDTH];
    if (!docs_read("docs/excel-xll.md", text, sizeof text) || !docs_names(text)) { return 0; }
    if (!docs_example(dll, example)) { return 0; }
    for (size_t i = 0; i < EXAMPLE_COUNT; ++i) { (void)puts(example[i]); }
    return docs_block(text, example, 1) && docs_mutations(text, example);
}

#endif
