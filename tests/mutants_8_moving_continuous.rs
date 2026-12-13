//! Given trains at the clamp boundaries, then the moving moment result stays on the span.
use ricemath_beams::moving_max_moment;

#[test]
fn moving_max_moment_section_and_front_stay_on_the_span_and_match_exact_cases() {
    // Given a train of 1 axle, when the span is 8, then the moment is P L / 4 at midspan, exactly.
    let m = moving_max_moment(8.0, &[3.0], &[]).unwrap();
    assert_eq!((m.value, m.section, m.front), (6.0, 4.0, 4.0));
    // Given 2 equal axles 2 apart on span 8, then the axle pair is centred about the span middle:
    // the larger axle section is 3 from the support, the moment is 2 * (3 * 5 / 8) * 3 ... checked
    // as the exact value 3 * (3 * 5 / 8 + 3 * 3 / 8) = 9.
    let m = moving_max_moment(8.0, &[3.0, 3.0], &[2.0]).unwrap();
    assert_eq!(m.value, 9.0);
    assert!(m.section >= 0.0 && m.section <= 8.0);
    assert!(m.front >= m.section && m.front - m.section <= 2.0);
    // Given an axle spacing equal to the span, when only one axle is on the span, then the
    // result is the single-axle moment.
    let m = moving_max_moment(8.0, &[3.0, 3.0], &[8.0]).unwrap();
    assert_eq!((m.value, m.section), (6.0, 4.0));
    // Given an all-zero train, then every field is zero.
    let m = moving_max_moment(8.0, &[0.0, 0.0], &[1.0]).unwrap();
    assert_eq!((m.value, m.section, m.front), (0.0, 0.0, 0.0));
}
