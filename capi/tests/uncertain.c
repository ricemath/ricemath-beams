/* C99 test of ricemath_beams_uncertain.h: both forms, NULL pointers, near_limit, jump, errors, threads. */
#include <math.h>
#include <pthread.h>
#include <stddef.h>
#include <stdio.h>
#include <string.h>
#include "second_measured.h"
#include "ricemath_beams_uncertain.h"
#include "second_measured.h"

static int failures;
#define CHECK(c) do { if (!(c)) { printf("FAIL line %d: %s\n", __LINE__, #c); failures++; } } while (0)

static rm_beams_beam_u point(double l, double a, double p, double sl, double sa, double sp) {
    rm_beams_beam_u b;
    memset(&b, 0, sizeof b);
    b.kind = RM_BEAMS_SIMPLE_POINT;
    b.args[0].value = l; b.args[0].std_dev = sl;
    b.args[1].value = a; b.args[1].std_dev = sa;
    b.args[2].value = p; b.args[2].std_dev = sp;
    return b;
}
static void *worker(void *arg) {
    rm_beams_beam_u b = point(4.0, 1.0, 8.0, 0.01, 0.01, 0.1);
    rm_beams_reactions_u_t r;
    memset(&r, 0, sizeof r);
    *(int *)arg = (int)rm_beams_reactions_u(&b, &r, NULL) + (r.force_a.std_dev > 0.0 ? 0 : 1);
    return NULL;
}

int main(void) {
    rm_beams_beam_u b = point(4.0, 1.0, 8.0, 0.01, 0.0, 0.1);
    rm_beams_reactions_u_t r;
    rm_beams_reactions_t plain;
    rm_beams_beam pb = { RM_BEAMS_SIMPLE_POINT, { 4.0, 1.0, 8.0, 0.0 } };
    CHECK(sizeof(rm_measured_out) == 24 && offsetof(rm_measured_out, note) == 16);
    CHECK(sizeof(rm_measured) == 16 && offsetof(rm_measured, std_dev) == 8);
    CHECK(rm_beams_reactions_u(&b, &r, NULL) == 0);
    CHECK(rm_beams_reactions(&pb, &plain, NULL) == 0);
    CHECK(memcmp(&r.force_a.value, &plain.force_a, sizeof(double)) == 0);
    CHECK(r.force_a.std_dev > 0.0 && r.force_a.note == 0);

    { /* the lower-level form gives the same std_dev and a gradient */
        double v[3] = { 4.0, 1.0, 8.0 }, s[3] = { 0.01, 0.0, 0.1 }, ov[4], os[4], g[12];
        int32_t on[4];
        CHECK(rm_beams_reactions_propagate(0, v, s, NULL, ov, os, on, g, NULL) == 0);
        CHECK(ov[0] == r.force_a.value && os[0] == r.force_a.std_dev);
        CHECK(g[1] == 0.0); /* exact input */
        CHECK(rm_beams_reactions_propagate(0, NULL, s, NULL, ov, os, on, g, NULL) == 4 + 256 * 2);
    }
    { /* errors write nothing */
        rm_beams_beam_u bad = point(4.0, 1.0, 8.0, 0.0, 0.0, -1.0);
        rm_beams_error_detail d;
        rm_beams_reactions_u_t keep;
        memset(&keep, 0x5a, sizeof keep);
        r = keep;
        CHECK(rm_beams_reactions_u(&bad, &r, &d) != 0);
        CHECK(memcmp(&r, &keep, sizeof r) == 0 && strcmp(d.field, "std_dev") == 0);
        CHECK(rm_beams_reactions_u(NULL, &r, NULL) == 4 + 256);
    }
    { /* near_limit */
        rm_beams_beam_u n = point(4.0, 0.01, 8.0, 0.0, 0.01, 0.0);
        CHECK(rm_beams_reactions_u(&n, &r, NULL) == 0);
        CHECK((r.force_a.note & 255) == RM_NOTE_NEAR_LIMIT);
        CHECK(rm_beams_note_text(r.force_a.note) != NULL);
    }
    { /* a jump of one of several outputs: status 0, only shear is unavailable */
        rm_beams_beam_u j = point(4.0, 2.0, 8.0, 0.0, 0.01, 0.0);
        rm_beams_response_u_t at;
        rm_measured x = { 2.0, 0.0 }, e = { 2.0, 0.0 }, i = { 3.0, 0.0 };
        CHECK(rm_beams_at_u(&j, x, e, i, &at, NULL) == 0);
        CHECK((at.shear.note & 255) == RM_NOTE_UNAVAILABLE && isnan(at.shear.value));
        CHECK(at.moment.note == 0);
    }
    { /* the only output has a jump: error 7, nothing written */
        rm_measured_out o = { 1.0, 1.0, 1 };
        rm_measured span = { 4.0, 0.0 }, sec = { 2.0, 0.01 }, lx = { 2.0, 0.0 };
        CHECK((rm_beams_influence_shear_u(span, sec, lx, &o, NULL) & 255) == RM_BEAMS_UNAVAILABLE);
        CHECK(o.value == 1.0 && o.note == 1);
    }
    {
        pthread_t t[4];
        int res[4], k;
        for (k = 0; k < 4; k++) pthread_create(&t[k], NULL, worker, &res[k]);
        for (k = 0; k < 4; k++) { pthread_join(t[k], NULL); CHECK(res[k] == 0); }
    }
    printf(failures ? "FAILED\n" : "uncertain C test ok\n");
    return failures != 0;
}
