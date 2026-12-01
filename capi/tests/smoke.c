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
#define GOOD(call, finite) do { CHECK((call) == RM_BEAMS_OK); CHECK(finite); } while (0)

/* The checks of one type: T is double or float, S is empty or _f32. */
<<<<<<< HEAD
#define TYPE_CHECKS(T, S)                                                                           \
    static void beam_checks##S(const char *group)                                                   \
    {                                                                                               \
        const T e = (T)2;                                                                           \
        const T i = (T)3;                                                                           \
        rm_beams_beam##S beam = {0, {(T)4, (T)1, (T)3, (T)2}};                                      \
        rm_beams_reactions##S##_t r;                                                                \
        rm_beams_response##S at;                                                                    \
        rm_beams_extremes##S##_t ex;                                                                \
        const T couple[1] = {(T)1};                                                                 \
        uint32_t kind;                                                                              \
                                                                                                    \
        /* Valid inputs: every beam kind. */                                                        \
        for (kind = RM_BEAMS_SIMPLE_POINT; kind <= RM_BEAMS_OVERHANG_UNIFORM; kind++) {             \
            beam.kind = kind;                                                                       \
            GOOD(rm_beams_reactions##S(&beam, &r), FINITE_REACTIONS(r));                            \
            GOOD(rm_beams_at##S(&beam, (T)1.5, e, i, &at), FINITE_RESPONSE(at));                    \
            GOOD(rm_beams_extremes##S(&beam, e, i, &ex), FINITE_EXTREMES(ex));                      \
        }                                                                                           \
        beam.kind = RM_BEAMS_SIMPLE_COUPLE;                                                         \
        GOOD(rm_beams_search_extremes##S(&beam, e, i, couple, 1, &ex), FINITE_EXTREMES(ex));        \
        GOOD(rm_beams_search_extremes##S(&beam, e, i, NULL, 0, &ex), FINITE_EXTREMES(ex));          \
    }                                                                                               \
                                                                                                    \
    static void loaded_checks##S(const char *group)                                                 \
    {                                                                                               \
        const T e = (T)2;                                                                           \
        const T i = (T)3;                                                                           \
        rm_beams_reactions##S##_t r;                                                                \
        rm_beams_response##S at;                                                                    \
        rm_beams_extremes##S##_t ex;                                                                \
        rm_beams_load##S loads[3] = {                                                               \
            {RM_BEAMS_LOAD_POINT, {(T)2, (T)10, (T)0, (T)0}},                                       \
            {RM_BEAMS_LOAD_COUPLE, {(T)3, (T)4, (T)0, (T)0}},                                       \
            {RM_BEAMS_LOAD_DISTRIBUTED, {(T)1, (T)5, (T)2, (T)3}}};                                 \
        rm_beams_loaded_beam##S loaded;                                                             \
                                                                                                    \
        loaded.length = (T)6;                                                                       \
        loaded.supports = RM_BEAMS_SIMPLE_SIMPLE;                                                   \
        loaded.loads = loads;                                                                       \
        loaded.count = 3;                                                                           \
        for (; loaded.supports <= RM_BEAMS_FIXED_SIMPLE; loaded.supports++) {                       \
            GOOD(rm_beams_loaded_reactions##S(&loaded, &r), FINITE_REACTIONS(r));                   \
            GOOD(rm_beams_loaded_at##S(&loaded, (T)2.5, e, i, &at), FINITE_RESPONSE(at));           \
            GOOD(rm_beams_loaded_extremes##S(&loaded, e, i, &ex), FINITE_EXTREMES(ex));             \
        }                                                                                           \
    }                                                                                               \
                                                                                                    \
    static void influence_moving_checks##S(const char *group)                                       \
    {                                                                                               \
        T scalar = (T)0;                                                                            \
        const T axles[3] = {(T)8, (T)32, (T)32};                                                    \
        const T spacings[2] = {(T)14, (T)14};                                                       \
        rm_beams_moving_moment##S moving;                                                           \
                                                                                                    \
        GOOD(rm_beams_influence_reaction_b##S((T)10, (T)2.5, &scalar), isfinite(scalar));           \
        GOOD(rm_beams_influence_shear##S((T)10, (T)2.5, (T)4, &scalar), isfinite(scalar));          \
        GOOD(rm_beams_influence_moment##S((T)10, (T)2.5, (T)4, &scalar), isfinite(scalar));         \
        GOOD(rm_beams_moving_max_moment_at##S((T)10, (T)2.5, axles, 3, spacings, 2, &moving),       \
             FINITE_MOVING(moving));                                                                \
        GOOD(rm_beams_moving_max_moment##S((T)10, axles, 3, spacings, 2, &moving),                  \
             FINITE_MOVING(moving));                                                                \
    }                                                                                               \
                                                                                                    \
    static void continuous_checks##S(const char *group)                                             \
    {                                                                                               \
        const T e = (T)2;                                                                           \
        const T i = (T)3;                                                                           \
        rm_beams_response##S at;                                                                    \
        const rm_beams_span_load##S spans[2] = {                                                    \
            {(T)4, (T)3, (T)0, (T)0}, {(T)4, (T)3, (T)2, (T)1}};                                    \
        rm_beams_span_ends##S ends[2];                                                              \
                                                                                                    \
        GOOD(rm_beams_continuous_span_ends##S(spans, 2, ends),                                      \
             FINITE_ENDS(ends[0]) && FINITE_ENDS(ends[1]));                                         \
        GOOD(rm_beams_continuous_at##S(spans, 2, 1, (T)1.5, e, i, &at), FINITE_RESPONSE(at));       \
    }                                                                                               \
                                                                                                    \
    static void exact_checks##S(const char *group)                                                  \
    {                                                                                               \
        const T e = (T)2;                                                                           \
        const T i = (T)3;                                                                           \
        rm_beams_beam##S beam = {0, {(T)4, (T)1, (T)3, (T)2}};                                      \
        rm_beams_reactions##S##_t r;                                                                \
        rm_beams_extremes##S##_t ex;                                                                \
        T scalar = (T)0;                                                                            \
        const T one_axle[1] = {(T)10};                                                              \
        rm_beams_moving_moment##S moving;                                                           \
        const rm_beams_span_load##S one_span[1] = {{(T)5, (T)2, (T)0, (T)0}};                       \
        rm_beams_span_ends##S ends[2];                                                              \
                                                                                                    \
        /* Exact values. */                                                                         \
        beam.kind = RM_BEAMS_SIMPLE_UNIFORM;                                                        \
        beam.args[0] = (T)6;                                                                        \
        beam.args[1] = (T)10;                                                                       \
        CHECK(rm_beams_reactions##S(&beam, &r) == RM_BEAMS_OK);                                     \
        CHECK(r.force_a == (T)30 && r.force_b == (T)30);                                            \
        CHECK(r.moment_a == (T)0 && r.moment_b == (T)0);                                            \
        CHECK(rm_beams_extremes##S(&beam, e, i, &ex) == RM_BEAMS_OK);                               \
        CHECK(ex.moment_value == (T)45 && ex.moment_x == (T)3);                                     \
        CHECK(rm_beams_influence_reaction_a##S((T)10, (T)2.5, &scalar) == RM_BEAMS_OK);             \
        CHECK(scalar == (T)0.75);                                                                   \
        CHECK(rm_beams_moving_max_moment_at##S((T)10, (T)2.5, one_axle, 1, NULL, 0, &moving)        \
              == RM_BEAMS_OK);                                                                      \
        CHECK(moving.value == (T)18.75 && moving.section == (T)2.5);                                \
        CHECK(rm_beams_continuous_span_ends##S(one_span, 1, ends) == RM_BEAMS_OK);                  \
        CHECK(ends[0].moment_left == (T)0 && ends[0].moment_right == (T)0);                         \
        CHECK(ends[0].shear_left == (T)5 && ends[0].shear_right == (T)-5);                          \
    }                                                                                               \
                                                                                                    \
    static void error_checks##S(const char *group)                                                  \
    {                                                                                               \
        rm_beams_beam##S beam = {0, {(T)6, (T)10, (T)3, (T)2}};                                     \
        rm_beams_reactions##S##_t r;                                                                \
        T scalar = (T)0;                                                                            \
        const T axles[3] = {(T)8, (T)32, (T)32};                                                    \
        const T spacings[2] = {(T)14, (T)14};                                                       \
        rm_beams_moving_moment##S moving;                                                           \
        rm_beams_error error;                                                                       \
                                                                                                    \
        /* Errors and the error record. */                                                          \
        beam.kind = 17;                                                                             \
        CHECK(rm_beams_reactions##S(&beam, &r) == RM_BEAMS_INVALID_INPUT);                          \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                          \
        CHECK(error.status == RM_BEAMS_INVALID_INPUT && same_text(error.name, "kind"));             \
        beam.kind = RM_BEAMS_SIMPLE_POINT;                                                          \
        beam.args[0] = (T)0;                                                                        \
        r.force_a = (T)41;                                                                          \
        CHECK(rm_beams_reactions##S(&beam, &r) == RM_BEAMS_INVALID_INPUT);                          \
        CHECK(r.force_a == (T)41);                                                                  \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                          \
        CHECK(same_text(error.name, "span"));                                                       \
        CHECK(rm_beams_moving_max_moment##S((T)10, axles, 3, spacings, 1, &moving)                  \
              == RM_BEAMS_LENGTH_MISMATCH);                                                         \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                          \
        CHECK(error.status == RM_BEAMS_LENGTH_MISMATCH);                                            \
        CHECK(error.expected == 2 && error.found == 1);                                             \
        CHECK(rm_beams_reactions##S(&beam, NULL) == RM_BEAMS_NULL_POINTER);                         \
        CHECK(rm_beams_influence_reaction_a##S((T)10, (T)2.5, &scalar) == RM_BEAMS_OK);             \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                          \
        CHECK(error.status == RM_BEAMS_OK);                                                         \
    }                                                                                               \
                                                                                                    \
    static void run_type##S(const char *group)                                                      \
    {                                                                                               \
        beam_checks##S(group);                                                                      \
        loaded_checks##S(group);                                                                    \
        influence_moving_checks##S(group);                                                          \
        continuous_checks##S(group);                                                                \
        exact_checks##S(group);                                                                     \
        error_checks##S(group);                                                                     \
=======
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
            GOOD(rm_beams_reactions##S(&beam, &r), FINITE_REACTIONS(r));                             \
            GOOD(rm_beams_at##S(&beam, (T)1.5, e, i, &at), FINITE_RESPONSE(at));                     \
            GOOD(rm_beams_extremes##S(&beam, e, i, &ex), FINITE_EXTREMES(ex));                       \
        }                                                                                            \
        beam.kind = RM_BEAMS_SIMPLE_COUPLE;                                                          \
        GOOD(rm_beams_search_extremes##S(&beam, e, i, couple, 1, &ex), FINITE_EXTREMES(ex));         \
        GOOD(rm_beams_search_extremes##S(&beam, e, i, NULL, 0, &ex), FINITE_EXTREMES(ex));           \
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
            GOOD(rm_beams_loaded_reactions##S(&loaded, &r), FINITE_REACTIONS(r));                    \
            GOOD(rm_beams_loaded_at##S(&loaded, (T)2.5, e, i, &at), FINITE_RESPONSE(at));            \
            GOOD(rm_beams_loaded_extremes##S(&loaded, e, i, &ex), FINITE_EXTREMES(ex));              \
        }                                                                                            \
    }                                                                                                \
    static void influence_and_moving_checks##S(const char *group)                                    \
    {                                                                                                \
        T scalar = (T)0;                                                                             \
        const T axles[3] = {(T)8, (T)32, (T)32};                                                     \
        const T spacings[2] = {(T)14, (T)14};                                                        \
        rm_beams_moving_moment##S moving;                                                            \
        GOOD(rm_beams_influence_reaction_b##S((T)10, (T)2.5, &scalar), isfinite(scalar));            \
        GOOD(rm_beams_influence_shear##S((T)10, (T)2.5, (T)4, &scalar), isfinite(scalar));           \
        GOOD(rm_beams_influence_moment##S((T)10, (T)2.5, (T)4, &scalar), isfinite(scalar));          \
        GOOD(rm_beams_moving_max_moment_at##S((T)10, (T)2.5, axles, 3, spacings, 2, &moving),        \
             FINITE_MOVING(moving));                                                                 \
        GOOD(rm_beams_moving_max_moment##S((T)10, axles, 3, spacings, 2, &moving),                   \
             FINITE_MOVING(moving));                                                                 \
    }                                                                                                \
    static void continuous_checks##S(const char *group)                                              \
    {                                                                                                \
        const T e = (T)2;                                                                            \
        const T i = (T)3;                                                                            \
        rm_beams_response##S at;                                                                     \
        const rm_beams_span_load##S spans[2] = {{(T)4, (T)3, (T)0, (T)0}, {(T)4, (T)3, (T)2, (T)1}}; \
        rm_beams_span_ends##S ends[2];                                                               \
        GOOD(rm_beams_continuous_span_ends##S(spans, 2, ends),                                       \
             FINITE_ENDS(ends[0]) && FINITE_ENDS(ends[1]));                                          \
        GOOD(rm_beams_continuous_at##S(spans, 2, 1, (T)1.5, e, i, &at), FINITE_RESPONSE(at));        \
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
        CHECK(rm_beams_reactions##S(&beam, &r) == RM_BEAMS_OK);                                      \
        CHECK(r.force_a == (T)30 && r.force_b == (T)30);                                             \
        CHECK(r.moment_a == (T)0 && r.moment_b == (T)0);                                             \
        CHECK(rm_beams_extremes##S(&beam, e, i, &ex) == RM_BEAMS_OK);                                \
        CHECK(ex.moment_value == (T)45 && ex.moment_x == (T)3);                                      \
        CHECK(rm_beams_influence_reaction_a##S((T)10, (T)2.5, &scalar) == RM_BEAMS_OK);              \
        CHECK(scalar == (T)0.75);                                                                    \
        CHECK(rm_beams_moving_max_moment_at##S((T)10, (T)2.5, one_axle, 1, NULL, 0, &moving)         \
              == RM_BEAMS_OK);                                                                       \
        CHECK(moving.value == (T)18.75 && moving.section == (T)2.5);                                 \
        CHECK(rm_beams_continuous_span_ends##S(one_span, 1, ends) == RM_BEAMS_OK);                   \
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
        rm_beams_error error;                                                                        \
        /* Errors and the error record. */                                                           \
        beam.kind = 17;                                                                              \
        CHECK(rm_beams_reactions##S(&beam, &r) == RM_BEAMS_INVALID_INPUT);                           \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                           \
        CHECK(error.status == RM_BEAMS_INVALID_INPUT && same_text(error.name, "kind"));              \
        beam.kind = RM_BEAMS_SIMPLE_POINT;                                                           \
        beam.args[0] = (T)0;                                                                         \
        r.force_a = (T)41;                                                                           \
        CHECK(rm_beams_reactions##S(&beam, &r) == RM_BEAMS_INVALID_INPUT);                           \
        CHECK(r.force_a == (T)41);                                                                   \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                           \
        CHECK(same_text(error.name, "span"));                                                        \
        CHECK(rm_beams_moving_max_moment##S((T)10, axles, 3, spacings, 1, &moving)                   \
              == RM_BEAMS_LENGTH_MISMATCH);                                                          \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                           \
        CHECK(error.status == RM_BEAMS_LENGTH_MISMATCH);                                             \
        CHECK(error.expected == 2 && error.found == 1);                                              \
        CHECK(rm_beams_reactions##S(&beam, NULL) == RM_BEAMS_NULL_POINTER);                          \
        CHECK(rm_beams_influence_reaction_a##S((T)10, (T)2.5, &scalar) == RM_BEAMS_OK);              \
        CHECK(rm_beams_last_error(&error) == RM_BEAMS_OK);                                           \
        CHECK(error.status == RM_BEAMS_OK);                                                          \
    }                                                                                                \
    static void run_type##S(const char *group)                                                       \
    {                                                                                                \
        beam_checks##S(group);                                                                       \
        loaded_checks##S(group);                                                                     \
        influence_and_moving_checks##S(group);                                                       \
        continuous_checks##S(group);                                                                 \
        exact_checks##S(group);                                                                      \
        error_checks##S(group);                                                                      \
>>>>>>> origin/dev-001
    }

TYPE_CHECKS(double, )
TYPE_CHECKS(float, _f32)

static void layout_checks(const char *group)
{
    CHECK(sizeof(rm_beams_error) == 128);
    CHECK(offsetof(rm_beams_error, expected) == 0);
    CHECK(offsetof(rm_beams_error, found) == 8);
    CHECK(offsetof(rm_beams_error, status) == 16);
    CHECK(offsetof(rm_beams_error, name) == 20);
    CHECK(offsetof(rm_beams_error, reason) == 48);
    CHECK(sizeof(rm_beams_beam) == 40);
    CHECK(offsetof(rm_beams_beam, args) == 8);
    CHECK(sizeof(rm_beams_beam_f32) == 20);
    CHECK(offsetof(rm_beams_beam_f32, args) == 4);
    CHECK(sizeof(rm_beams_load) == 40);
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
    }
    CHECK(same_text(rm_beams_status_name(99), "unknown"));
    CHECK(same_text(rm_beams_kind_name(0), "simple_point"));
    CHECK(rm_beams_kind_name(17) == NULL);
    CHECK(version != NULL && version[0] != '\0');
    CHECK(rm_beams_reactions_f32(&huge, &r) == RM_BEAMS_NO_VALUE);
}

int main(void)
{
    layout_checks("layout");
    /* A wrong layout would let the library write outside the records of this program. */
    if (failures == 0) {
        run_type("double");
        run_type_f32("float");
        name_checks("names");
    }
    printf("%d checks, %d failed\n", checks, failures);
    return failures == 0 ? 0 : 1;
}
