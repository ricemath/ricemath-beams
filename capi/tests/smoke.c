/* C99 smoke test: calls each exported function and checks that the header agrees with Rust. */
#include <math.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>

#include "ricemath_beams.h"

static int checks = 0;
static int failures = 0;

static void check(int ok, const char *group, const char *name)
{
    checks++;
    if (!ok) {
        failures++;
        printf("FAILED: %s: %s\n", group, name);
    }
}

static int same_text(const char *got, const char *want)
{
    return got != NULL && strcmp(got, want) == 0;
}

#define CHECK(c) check((c), group, #c)
#define FINITE4(v, a, b, c, d) (isfinite((v).a) && isfinite((v).b) && isfinite((v).c) && isfinite((v).d))
#define FINITE_REACTIONS(v) FINITE4(v, force_a, force_b, moment_a, moment_b)
#define FINITE_RESPONSE(v) FINITE4(v, shear, moment, slope, deflection)
#define FINITE_EXTREMES(v) FINITE4(v, moment_value, moment_x, deflection_value, deflection_x)
#define FINITE_ENDS(v) FINITE4(v, moment_left, moment_right, shear_left, shear_right)
#define FINITE_MOVING(v) (isfinite((v).value) && isfinite((v).section) && isfinite((v).front))
/* A call with status 0 whose output passes the finite test. */
#define GOOD(call, finite) (CHECK((call) == RM_BEAMS_OK), CHECK(finite))

/* The checks of one type: T is double or float, S is empty or _f32. */
#define TYPE_CHECKS(T, S) \
    static void beam_checks##S(const char *group)                                                    \
    {                                                                                                \
        const T e = (T)2;                                                                            \
        const T i = (T)3;                                                                            \
        rm_beams_beam##S beam = {0, {(T)4, (T)1, (T)3, (T)2}};                                       \
        rm_beams_reactions##S##_t r;                                                                 \
        rm_beams_response##S at;                                                                     \
        rm_beams_extremes##S##_t ex;                                                                 \
        const T couple[1] = {(T)1};                                                                  \
        uint32_t kind;                                                                               \
        /* Valid inputs: every beam kind. */                                                         \
        for (kind = RM_BEAMS_SIMPLE_POINT; kind <= RM_BEAMS_OVERHANG_UNIFORM; kind++) {              \
            beam.kind = kind;                                                                        \
            GOOD(rm_beams_reactions##S(&beam, &r, NULL), FINITE_REACTIONS(r));                             \
            GOOD(rm_beams_at##S(&beam, (T)1.5, e, i, &at, NULL), FINITE_RESPONSE(at));                     \
            GOOD(rm_beams_extremes##S(&beam, e, i, &ex, NULL), FINITE_EXTREMES(ex));                       \
        }                                                                                            \
        beam.kind = RM_BEAMS_SIMPLE_COUPLE;                                                          \
        GOOD(rm_beams_search_extremes##S(&beam, e, i, couple, 1, &ex, NULL), FINITE_EXTREMES(ex));         \
        GOOD(rm_beams_search_extremes##S(&beam, e, i, NULL, 0, &ex, NULL), FINITE_EXTREMES(ex));           \
    }                                                                                                \
    static void loaded_checks##S(const char *group)                                                  \
    {                                                                                                \
        const T e = (T)2;                                                                            \
        const T i = (T)3;                                                                            \
        rm_beams_reactions##S##_t r;                                                                 \
        rm_beams_response##S at;                                                                     \
        rm_beams_extremes##S##_t ex;                                                                 \
        rm_beams_load##S loads[3] = {                                                                \
            {RM_BEAMS_LOAD_POINT, {(T)2, (T)10, (T)0, (T)0}},                                        \
            {RM_BEAMS_LOAD_COUPLE, {(T)3, (T)4, (T)0, (T)0}},                                        \
            {RM_BEAMS_LOAD_DISTRIBUTED, {(T)1, (T)5, (T)2, (T)3}}};                                  \
        rm_beams_loaded_beam##S loaded;                                                              \
        loaded.length = (T)6;                                                                        \
        loaded.supports = RM_BEAMS_SIMPLE_SIMPLE;                                                    \
        loaded.loads = loads;                                                                        \
        loaded.count = 3;                                                                            \
        for (; loaded.supports <= RM_BEAMS_FIXED_SIMPLE; loaded.supports++) {                        \
            GOOD(rm_beams_loaded_reactions##S(&loaded, &r, NULL), FINITE_REACTIONS(r));                    \
            GOOD(rm_beams_loaded_at##S(&loaded, (T)2.5, e, i, &at, NULL), FINITE_RESPONSE(at));            \
            GOOD(rm_beams_loaded_extremes##S(&loaded, e, i, &ex, NULL), FINITE_EXTREMES(ex));              \
        }                                                                                            \
    }                                                                                                \
    static void influence_and_moving_checks##S(const char *group)                                    \
    {                                                                                                \
        T scalar = (T)0;                                                                             \
        const T axles[3] = {(T)8, (T)32, (T)32};                                                     \
        const T spacings[2] = {(T)14, (T)14};                                                        \
        rm_beams_moving_moment##S moving;                                                            \
        GOOD(rm_beams_influence_reaction_b##S((T)10, (T)2.5, &scalar, NULL), isfinite(scalar));            \
        GOOD(rm_beams_influence_shear##S((T)10, (T)2.5, (T)4, &scalar, NULL), isfinite(scalar));           \
        GOOD(rm_beams_influence_deflection##S((T)10, (T)2.5, (T)4, (T)2, (T)3, &scalar, NULL), isfinite(scalar)); \
        GOOD(rm_beams_influence_slope##S((T)10, (T)2.5, (T)4, (T)2, (T)3, &scalar, NULL), isfinite(scalar)); \
        GOOD(rm_beams_influence_moment##S((T)10, (T)2.5, (T)4, &scalar, NULL), isfinite(scalar));          \
        GOOD(rm_beams_moving_max_moment_at##S((T)10, (T)2.5, axles, 3, spacings, 2, &moving, NULL),        \
             FINITE_MOVING(moving));                                                                 \
        GOOD(rm_beams_moving_max_moment##S((T)10, axles, 3, spacings, 2, &moving, NULL),                   \
             FINITE_MOVING(moving));                                                                 \
    }                                                                                                \
    static void continuous_checks##S(const char *group)                                              \
    {                                                                                                \
        const T e = (T)2;                                                                            \
        const T i = (T)3;                                                                            \
        rm_beams_response##S at;                                                                     \
        const rm_beams_span_load##S spans[2] = {{(T)4, (T)3, (T)0, (T)0}, {(T)4, (T)3, (T)2, (T)1}}; \
        rm_beams_span_ends##S ends[2]; \
        rm_beams_extremes##S##_t extremes[2]; \
        GOOD(rm_beams_continuous_extremes##S(spans, 2, e, i, extremes, NULL), \
             FINITE_EXTREMES(extremes[0]) && FINITE_EXTREMES(extremes[1]));                                                               \
        GOOD(rm_beams_continuous_span_ends##S(spans, 2, ends, NULL),                                       \
             FINITE_ENDS(ends[0]) && FINITE_ENDS(ends[1]));                                          \
        GOOD(rm_beams_continuous_at##S(spans, 2, 1, (T)1.5, e, i, &at, NULL), FINITE_RESPONSE(at));        \
    }                                                                                                \
    static void exact_checks##S(const char *group)                                                   \
    {                                                                                                \
        const T e = (T)2;                                                                            \
        const T i = (T)3;                                                                            \
        rm_beams_beam##S beam = {0, {(T)4, (T)1, (T)3, (T)2}};                                       \
        rm_beams_reactions##S##_t r;                                                                 \
        rm_beams_extremes##S##_t ex;                                                                 \
        T scalar = (T)0;                                                                             \
        const T one_axle[1] = {(T)10};                                                               \
        rm_beams_moving_moment##S moving;                                                            \
        const rm_beams_span_load##S one_span[1] = {{(T)5, (T)2, (T)0, (T)0}};                        \
        rm_beams_span_ends##S ends[1];                                                               \
        /* Exact values. */                                                                          \
        beam.kind = RM_BEAMS_SIMPLE_UNIFORM;                                                         \
        beam.args[0] = (T)6;                                                                         \
        beam.args[1] = (T)10;                                                                        \
        CHECK(rm_beams_reactions##S(&beam, &r, NULL) == RM_BEAMS_OK);                                      \
        CHECK(r.force_a == (T)30 && r.force_b == (T)30);                                             \
        CHECK(r.moment_a == (T)0 && r.moment_b == (T)0);                                             \
        CHECK(rm_beams_extremes##S(&beam, e, i, &ex, NULL) == RM_BEAMS_OK);                                \
        CHECK(ex.moment_value == (T)45 && ex.moment_x == (T)3);                                      \
        CHECK(rm_beams_influence_reaction_a##S((T)10, (T)2.5, &scalar, NULL) == RM_BEAMS_OK);              \
        CHECK(scalar == (T)0.75);                                                                    \
        CHECK(rm_beams_moving_max_moment_at##S((T)10, (T)2.5, one_axle, 1, NULL, 0, &moving, NULL)         \
              == RM_BEAMS_OK);                                                                       \
        CHECK(moving.value == (T)18.75 && moving.section == (T)2.5);                                 \
        CHECK(rm_beams_continuous_span_ends##S(one_span, 1, ends, NULL) == RM_BEAMS_OK);                   \
        CHECK(ends[0].moment_left == (T)0 && ends[0].moment_right == (T)0);                          \
        CHECK(ends[0].shear_left == (T)5 && ends[0].shear_right == (T)-5);                           \
    }                                                                                                \
    static void error_checks##S(const char *group)                                                   \
    {                                                                                                \
        rm_beams_beam##S beam = {0, {(T)4, (T)1, (T)3, (T)2}};                                       \
        rm_beams_reactions##S##_t r;                                                                 \
        const T axles[3] = {(T)8, (T)32, (T)32};                                                     \
        const T spacings[2] = {(T)14, (T)14};                                                        \
        T scalar = (T)0;                                                                             \
        rm_beams_moving_moment##S moving;                                                            \
        rm_beams_response##S at = {(T)41, (T)42, (T)43, (T)44};                                     \
        /* Exact codes and unchanged scalar outputs in both precisions. */                          \
        beam.kind = 99;                                                                             \
        r.force_a = (T)41; r.force_b = (T)42; r.moment_a = (T)43; r.moment_b = (T)44;               \
        CHECK(rm_beams_reactions##S(&beam, &r, NULL) == 257);                                             \
        CHECK(rm_beams_reactions##S(NULL, &r, NULL) == 260);                                              \
        CHECK(rm_beams_reactions##S(&beam, NULL, NULL) == 516);                                           \
        CHECK(r.force_a == (T)41 && r.force_b == (T)42 && r.moment_a == (T)43 && r.moment_b == (T)44);\
        beam.kind = RM_BEAMS_SIMPLE_POINT;                                                          \
        CHECK(rm_beams_at##S(&beam, (T)-1, (T)2, (T)3, &at, NULL) == 513);                                \
        CHECK(at.shear == (T)41 && at.moment == (T)42 && at.slope == (T)43 && at.deflection == (T)44);\
        beam.args[0] = (T)0;                                                                        \
        CHECK(rm_beams_reactions##S(&beam, &r, NULL) == 257);                                             \
        CHECK(r.force_a == (T)41 && r.force_b == (T)42 && r.moment_a == (T)43 && r.moment_b == (T)44);\
        moving.value = (T)41; moving.section = (T)42; moving.front = (T)43;                         \
        CHECK(rm_beams_moving_max_moment##S((T)10, axles, 3, spacings, 1, &moving, NULL) == 1026);        \
        CHECK(moving.value == (T)41 && moving.section == (T)42 && moving.front == (T)43);           \
        CHECK(rm_beams_moving_max_moment##S((T)10, axles, 3, spacings, 1, NULL, NULL) == 1540);           \
        CHECK(rm_beams_error_kind(513) == RM_BEAMS_INVALID_INPUT);                                  \
        CHECK(same_text(rm_beams_error_kind_name(513), "invalid_input"));                           \
        CHECK(rm_beams_influence_reaction_a##S((T)10, (T)2.5, &scalar, NULL) == RM_BEAMS_OK);             \
    }                                                                                                \
    static void run_type##S(const char *group)                                                       \
    {                                                                                                \
        beam_checks##S(group);                                                                       \
        loaded_checks##S(group);                                                                     \
        influence_and_moving_checks##S(group);                                                       \
        continuous_checks##S(group);                                                                 \
        exact_checks##S(group);                                                                      \
        error_checks##S(group);                                                                      \
    }

TYPE_CHECKS(double, )
TYPE_CHECKS(float, _f32)

static void layout_checks(const char *group)
{
    CHECK(sizeof(rm_beams_beam) == 40);
    CHECK(offsetof(rm_beams_beam, args) == 8);
    CHECK(sizeof(rm_beams_beam_f32) == 20);
    CHECK(offsetof(rm_beams_beam_f32, args) == 4);
    CHECK(sizeof(rm_beams_load) == 40);
}

/* Given caller-owned detail, when errors and success run, then layout and contents agree. */
static void detail_checks(const char *group)
{
    const rm_beams_beam bad = {RM_BEAMS_SIMPLE_POINT, {0, 2, 10, 0}};
    const double axles[3] = {8, 32, 32};
    const double spacings[2] = {14, 14};
    rm_beams_reactions_t r;
    rm_beams_moving_moment m;
    rm_beams_error_detail d;
    rm_beams_error_detail zero;
    memset(&d, 1, sizeof(d));
    memset(&zero, 0, sizeof(zero));
    CHECK(sizeof(rm_beams_error_detail) == 208);
    CHECK(offsetof(rm_beams_error_detail, code) == 0);
    CHECK(offsetof(rm_beams_error_detail, set) == 4);
    CHECK(offsetof(rm_beams_error_detail, expected) == 8);
    CHECK(offsetof(rm_beams_error_detail, found) == 16);
    CHECK(offsetof(rm_beams_error_detail, index) == 24);
    CHECK(offsetof(rm_beams_error_detail, expected_value) == 32);
    CHECK(offsetof(rm_beams_error_detail, found_value) == 40);
    CHECK(offsetof(rm_beams_error_detail, field) == 48);
    CHECK(offsetof(rm_beams_error_detail, reason) == 80);
    CHECK(rm_beams_reactions(&bad, &r, &d) == 257);
    CHECK(d.code == 257 && strcmp(d.field, "span") == 0);
    CHECK(strcmp(d.reason, "must be finite and greater than 0") == 0);
    CHECK(rm_beams_moving_max_moment(10, axles, 3, spacings, 1, &m, &d) == 1026);
    CHECK(d.code == 1026 && d.expected == 2 && d.found == 1 && d.set == 3);
    CHECK(rm_beams_moving_max_moment(10, axles, 3, spacings, 2, &m, &d) == 0);
    CHECK(memcmp((const void *)&d, (const void *)&zero, sizeof(d)) == 0);
}

static void name_checks(const char *group)
{
    static const char *const statuses[7] = {"ok", "invalid_input", "length_mismatch", "no_value",
                                            "null_pointer", "panic", "unknown_error"};
    const rm_beams_beam_f32 huge = {RM_BEAMS_SIMPLE_UNIFORM, {1e30f, 1e30f, 0.0f, 0.0f}};
    rm_beams_reactions_f32_t r;
    const char *version = rm_beams_version();
    int32_t status;

    for (status = RM_BEAMS_OK; status <= RM_BEAMS_UNKNOWN_ERROR; status++) {
        check(same_text(rm_beams_status_name(status), statuses[status]), group, statuses[status]);
        CHECK(same_text(rm_beams_error_kind_name(status), statuses[status]));
        CHECK(same_text(rm_beams_error_kind_name(status + 256), statuses[status]));
    }
    CHECK(same_text(rm_beams_status_name(99), "unknown"));
    CHECK(same_text(rm_beams_error_kind_name(99), "unknown"));
    CHECK(same_text(rm_beams_kind_name(0), "simple_point"));
    CHECK(rm_beams_kind_name(17) == NULL);
    CHECK(version != NULL && version[0] != '\0');
    CHECK(rm_beams_reactions_f32(&huge, &r, NULL) == RM_BEAMS_NO_VALUE);
}

/* The header of the general stiffness method against the library: a cantilever. */
static void stiffness_checks(const char *group)
{
    const rm_beams_load load = {RM_BEAMS_LOAD_POINT, {2.0, 3.0, 0.0, 0.0}};
    const rm_beams_stiffness_span span = {2.0, 1.0, 1.0, &load, 1};
    const uint32_t nodes[2] = {RM_BEAMS_NODE_FIXED, RM_BEAMS_NODE_FREE};
    rm_beams_span_solution s;
    CHECK(rm_beams_stiffness_solve(&span, 1, nodes, 2, &s, NULL) == RM_BEAMS_OK);
    CHECK(s.moment_a < -5.999 && s.moment_a > -6.001);
    CHECK(s.deflection_b < -7.999 && s.deflection_b > -8.001);
}

/* The whole beam check: the two worked examples, a refused input and a null pointer. */
static int near(double got, double want)
{
    return fabs(got - want) <= 1e-9 * fabs(want);
}

static void whole_beam_checks(const char *group)
{
    rm_beams_beam_check_t c;
    rm_beams_beam_check_f32_t cf;
    rm_beams_error_detail d;
    int32_t code;
    CHECK(rm_beams_beam_check(6.0, RM_BEAMS_CASE_SIMPLE_UNIFORM, 0.0, 10000.0, 210e9, 8.356e-5, 0.15, &c, NULL) == RM_BEAMS_OK);
    CHECK(near(c.force_a, 30000.0) && near(c.force_b, 30000.0) && near(c.largest_shear, 30000.0));
    CHECK(near(c.moment_value, 45000.0) && near(c.moment_x, 3.0));
    CHECK(near(c.deflection_value, -0.00961669971962) && near(c.deflection_x, 3.0));
    CHECK(near(c.stress, 80780277.6448) && near(c.span_ratio, 623.914666667) && c.has_span_ratio == 1);
    CHECK(rm_beams_beam_check(2.0, RM_BEAMS_CASE_CANTILEVER_POINT, 2.0, 5000.0, 11e9, 0.1 * 0.2 * 0.2 * 0.2 / 12.0, 0.1, &c, NULL) == RM_BEAMS_OK);
    CHECK(near(c.force_a, 5000.0) && near(c.moment_a, -10000.0) && near(c.moment_value, -10000.0) && c.moment_x == 0.0);
    CHECK(near(c.deflection_value, -0.0181818181818) && near(c.deflection_x, 2.0));
    CHECK(near(c.stress, 15000000.0) && near(c.span_ratio, 110.0));
    CHECK(rm_beams_beam_check_f32(2.0f, RM_BEAMS_CASE_CANTILEVER_POINT, 2.0f, 5000.0f, 11e9f, 6.6666667e-5f, 0.1f, &cf, NULL) == RM_BEAMS_OK);
    CHECK(cf.has_span_ratio == 1 && fabsf(cf.force_a - 5000.0f) < 1.0f);
    /* A negative length names the argument at position 0. */
    code = rm_beams_beam_check(-1.0, RM_BEAMS_CASE_SIMPLE_UNIFORM, 0.0, 1.0, 1.0, 1.0, 1.0, &c, &d);
    CHECK(code == RM_BEAMS_INVALID_INPUT + 256 * 1 && strcmp(d.field, "length") == 0);
    code = rm_beams_beam_check(1.0, RM_BEAMS_CASE_SIMPLE_UNIFORM, 0.0, 1.0, 1.0, 1.0, NAN, &c, &d);
    CHECK(code == RM_BEAMS_INVALID_INPUT + 256 * 7 && strcmp(d.field, "extreme_fibre") == 0);
    code = rm_beams_beam_check(1.0, 99, 0.0, 1.0, 1.0, 1.0, 1.0, &c, &d);
    CHECK(code == RM_BEAMS_INVALID_INPUT + 256 * 2 && strcmp(d.field, "case_kind") == 0);
    code = rm_beams_beam_check(1.0, RM_BEAMS_CASE_SIMPLE_POINT, 0.5, INFINITY, 1.0, 1.0, 1.0, &c, &d);
    CHECK(code == RM_BEAMS_INVALID_INPUT + 256 * 4 && strcmp(d.field, "load") == 0);
    CHECK(rm_beams_beam_check(1.0, RM_BEAMS_CASE_SIMPLE_UNIFORM, 0.0, 1.0, 1.0, 1.0, 1.0, NULL, &d) == RM_BEAMS_NULL_POINTER + 256 * 8);
}

int main(void)
{
    layout_checks("layout");
    /* A wrong layout would let the library write outside the records of this program. */
    if (failures == 0) {
        run_type("double");
        run_type_f32("float");
        name_checks("names");
        detail_checks("details");
        stiffness_checks("stiffness");
        whole_beam_checks("whole_beam");
    }
    printf("%d checks, %d failed\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
