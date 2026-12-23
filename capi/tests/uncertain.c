/* C99 test of ricemath_beams_uncertain.h: both forms, NULL pointers, near_limit, jump, errors, threads. */
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <string.h>
#include "second_measured.h"
#include "ricemath_beams_uncertain.h"

static int failures;
static void check(int ok, int line) {
    if (!ok) {
        printf("FAIL line %d\n", line);
        failures++;
    }
}
#define CHECK(c) check((c) != 0, __LINE__)

static uint64_t bits(double x) {
    uint64_t u;
    memcpy(&u, &x, sizeof u);
    return u;
}
static int same_out(rm_measured_out a, rm_measured_out b) {
    return bits(a.value) == bits(b.value) && bits(a.std_dev) == bits(b.std_dev) && a.note == b.note;
}
static int same_reactions(const rm_beams_reactions_u_t *a, const rm_beams_reactions_u_t *b) {
    return same_out(a->force_a, b->force_a) && same_out(a->force_b, b->force_b) &&
           same_out(a->moment_a, b->moment_a) && same_out(a->moment_b, b->moment_b);
}

static rm_beams_beam_u point(double l, double a, double p, double sl, double sa, double sp) {
    rm_beams_beam_u b;
    memset(&b, 0, sizeof b);
    b.kind = RM_BEAMS_SIMPLE_POINT;
    b.args[0].value = l;
    b.args[0].std_dev = sl;
    b.args[1].value = a;
    b.args[1].std_dev = sa;
    b.args[2].value = p;
    b.args[2].std_dev = sp;
    return b;
}
static void *worker(void *arg) {
    rm_beams_beam_u b = point(4.0, 1.0, 8.0, 0.01, 0.01, 0.1);
    rm_beams_reactions_u_t r;
    memset(&r, 0, sizeof r);
    *(int *)arg = (int)rm_beams_reactions_u(&b, &r, NULL) + (r.force_a.std_dev > 0.0 ? 0 : 1);
    return NULL;
}

static void test_layout_and_plain_bits(rm_beams_reactions_u_t *r) {
    rm_beams_beam_u b = point(4.0, 1.0, 8.0, 0.01, 0.0, 0.1);
    rm_beams_reactions_t plain;
    rm_beams_beam pb = {RM_BEAMS_SIMPLE_POINT, {4.0, 1.0, 8.0, 0.0}};
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(rm_beams_reactions_u(&b, r, NULL) == 0);
    CHECK(rm_beams_reactions(&pb, &plain, NULL) == 0);
    CHECK(bits(r->force_a.value) == bits(plain.force_a));
    CHECK(r->force_a.std_dev > 0.0 && r->force_a.note == 0);
}

static void test_propagate(const rm_beams_reactions_u_t *r) {
    const double v[3] = {4.0, 1.0, 8.0};
    const double s[3] = {0.01, 0.0, 0.1};
    double ov[4];
    double os[4];
    double g[12];
    int32_t on[4];
    CHECK(rm_beams_reactions_propagate(0, v, s, NULL, ov, os, on, g, NULL) == 0);
    CHECK(ov[0] == r->force_a.value && os[0] == r->force_a.std_dev);
    CHECK(g[1] != 0.0 && g[1] == g[1]); /* exact input: full partial derivative */
    CHECK(rm_beams_reactions_propagate(0, NULL, s, NULL, ov, os, on, g, NULL) == 4 + 256 * 2);
}

static void test_errors(rm_beams_reactions_u_t *r) {
    rm_beams_beam_u bad = point(4.0, 1.0, 8.0, 0.0, 0.0, -1.0);
    rm_beams_error_detail d;
    rm_beams_reactions_u_t keep;
    memset(&keep, 0x5a, sizeof keep);
    *r = keep;
    CHECK(rm_beams_reactions_u(&bad, r, &d) != 0);
    CHECK(same_reactions(r, &keep) && strcmp(d.field, "std_dev") == 0);
    CHECK(rm_beams_reactions_u(NULL, r, NULL) == 4 + 256);
}

static void test_near_limit(rm_beams_reactions_u_t *r) {
    rm_beams_beam_u n = point(4.0, 0.01, 8.0, 0.0, 0.01, 0.0);
    CHECK(rm_beams_reactions_u(&n, r, NULL) == 0);
    CHECK((r->force_a.note & 255) == RM_NOTE_NEAR_LIMIT);
    CHECK(rm_beams_note_text(r->force_a.note) != NULL);
}

static void test_jumps(void) {
    /* a jump of one of several outputs: status 0, only shear is unavailable */
    rm_beams_beam_u j = point(4.0, 2.0, 8.0, 0.0, 0.01, 0.0);
    rm_beams_response_u_t at;
    rm_measured x = {2.0, 0.0};
    rm_measured e = {2.0, 0.0};
    rm_measured i = {3.0, 0.0};
    rm_measured_out o = {1.0, 1.0, 1};
    rm_measured span = {4.0, 0.0};
    rm_measured sec = {2.0, 0.01};
    rm_measured lx = {2.0, 0.0};
    CHECK(rm_beams_at_u(&j, x, e, i, &at, NULL) == 0);
    CHECK((at.shear.note & 255) == RM_NOTE_UNAVAILABLE && isnan(at.shear.value));
    CHECK((at.moment.note & 255) != RM_NOTE_UNAVAILABLE && isfinite(at.moment.value)); /* a corner: valid */
    CHECK(at.deflection.note == 0 && isfinite(at.deflection.std_dev));
    /* the only output has a jump: error 7, nothing written */
    CHECK((rm_beams_influence_shear_u(span, sec, lx, &o, NULL) & 255) == RM_BEAMS_UNAVAILABLE);
    CHECK(o.value == 1.0 && o.note == 1);
}

static void test_threads(void) {
    pthread_t t[4];
    int res[4];
    int k;
    for (k = 0; k < 4; k++) {
        pthread_create(&t[k], NULL, worker, &res[k]);
    }
    for (k = 0; k < 4; k++) {
        pthread_join(t[k], NULL);
        CHECK(res[k] == 0);
    }
}

int main(void) {
    rm_beams_reactions_u_t r;
    test_layout_and_plain_bits(&r);
    test_propagate(&r);
    test_errors(&r);
    test_near_limit(&r);
    test_jumps();
    test_threads();
    printf(failures ? "FAILED\n" : "uncertain C test ok\n");
    return failures != 0;
}
