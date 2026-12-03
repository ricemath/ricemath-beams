//! Boundary and equilibrium regressions for moving and continuous beams.
use ricemath_beams::moving_max_moment;

#[test]
fn separated_axles_choose_the_earliest_single_axle_peak() {
    // Given axles separated by more than a span, when the maximum is requested,
    // then only one axle can contribute and P L / 4 fixes the peak exactly.
    for (axles, front) in [([1.0, 2.0, 4.0], 44.0_f64), ([4.0, 2.0, 1.0], 4.0_f64)] {
        let m = moving_max_moment(8.0_f64, &axles, &[20.0, 20.0]).unwrap();
        assert_eq!(m.value.to_bits(), 8.0_f64.to_bits());
        assert_eq!(m.section.to_bits(), 4.0_f64.to_bits());
        assert_eq!(m.front.to_bits(), front.to_bits());
    }
}

#[test]
fn unloaded_axles_do_not_change_a_single_force_peak() {
    // Given one nonzero axle and two zero axles with boundary spacings, when
    // searched, then the force still peaks at midspan with moment P L / 4.
    for first in [0.25_f64, 4.0, 8.0, 16.0] {
        for second in [0.25_f64, 4.0, 8.0, 16.0] {
            for live in 0..3 {
                let mut axles = [0.0; 3];
                axles[live] = 4.0;
                let front = [4.0, 4.0 + first, 4.0 + first + second][live];
                let m = moving_max_moment(8.0, &axles, &[first, second]).unwrap();
                assert_eq!(m.value.to_bits(), 8.0_f64.to_bits());
                assert_eq!(m.section.to_bits(), 4.0_f64.to_bits());
                assert_eq!(m.front.to_bits(), front.to_bits());
            }
        }
    }
}

#[test]
fn equal_separated_peaks_keep_the_first_front_in_both_precisions() {
    // Given equal axles at least one span apart, when either can peak alone,
    // then the exact P L / 4 tie keeps the smaller front, including f32.
    for spacing in [8.0_f64, 16.0] {
        let m = moving_max_moment(8.0, &[4.0, 4.0], &[spacing]).unwrap();
        assert_eq!(m.value.to_bits(), 8.0_f64.to_bits());
        assert_eq!(m.section.to_bits(), 4.0_f64.to_bits());
        assert_eq!(m.front.to_bits(), 4.0_f64.to_bits());
    }
    for spacing in [8.0_f32, 16.0] {
        let m = moving_max_moment(8.0, &[4.0, 4.0], &[spacing]).unwrap();
        assert_eq!(m.value.to_bits(), 8.0_f32.to_bits());
        assert_eq!(m.section.to_bits(), 4.0_f32.to_bits());
        assert_eq!(m.front.to_bits(), 4.0_f32.to_bits());
    }
}

#[test]
fn reported_peak_is_attained_by_the_whole_train() {
    // Given mixed axle weights and boundary spacings, when a peak is returned,
    // then evaluating the whole train at that section attains the same peak.
    for spacing in [0.25_f64, 2.0, 4.0, 8.0, 16.0] {
        for axles in [
            [1.0, 2.0, 4.0, 8.0],
            [8.0, 4.0, 2.0, 1.0],
            [1.0, 0.0, 8.0, 0.0],
            [f64::EPSILON, 1.0, f64::EPSILON, 1.0],
            [1.0, f64::EPSILON, 1.0, f64::EPSILON],
            [1.0, 1.0, 1.0, 1.0],
        ] {
            let spacings = [spacing, spacing / 2.0, spacing * 2.0];
            let m = moving_max_moment(8.0, &axles, &spacings).unwrap();
            assert!((0.0..=8.0).contains(&m.section));
            let at =
                ricemath_beams::moving_max_moment_at(8.0, m.section, &axles, &spacings).unwrap();
            assert_eq!(m.value.to_bits(), at.value.to_bits());
            let mid = ricemath_beams::moving_max_moment_at(8.0, 4.0, &axles, &spacings).unwrap();
            assert!(m.value >= mid.value);
        }
    }
}

#[test]
fn two_loaded_axles_choose_the_earlier_interior_peak() {
    // Given two forces of four spaced four apart on a span of eight, when the
    // train crosses, then statics gives the tied peaks (front, section) = (5, 5)
    // and (7, 3), each of moment nine; the earlier front wins.
    let m = moving_max_moment(8.0_f64, &[4.0, 4.0], &[4.0]).unwrap();
    assert_eq!(m.value.to_bits(), 9.0_f64.to_bits());
    assert_eq!(m.section.to_bits(), 5.0_f64.to_bits());
    assert_eq!(m.front.to_bits(), 5.0_f64.to_bits());
    let m = moving_max_moment(8.0_f32, &[4.0, 4.0], &[4.0]).unwrap();
    assert_eq!(m.value.to_bits(), 9.0_f32.to_bits());
    assert_eq!(m.section.to_bits(), 5.0_f32.to_bits());
    assert_eq!(m.front.to_bits(), 5.0_f32.to_bits());
}

#[test]
fn overflowing_axle_positions_report_no_value() {
    // Given the sole loaded axle beyond an overflowing sum of finite spacings,
    // when searched, then a nonfinite peak position reports NoValue (input rule I7).
    assert!(matches!(
        moving_max_moment(8.0_f64, &[0.0, 0.0, 1.0], &[f64::MAX, f64::MAX]),
        Err(ricemath_beams::Error::NoValue { .. })
    ));
    assert!(matches!(
        moving_max_moment(8.0_f32, &[0.0, 0.0, 1.0], &[f32::MAX, f32::MAX]),
        Err(ricemath_beams::Error::NoValue { .. })
    ));
}

#[test]
fn finite_single_force_peaks_remain_successful_at_large_offsets() {
    // Given one unit force with a finite exact peak and front, when intermediate
    // products overflow, then the public result still succeeds rather than errors.
    let span = f32::from_bits(254 << 23);
    let m = moving_max_moment(span, &[0.0_f32, 1.0], &[3.0 * (span / 4.0)]).unwrap();
    // A unit force at quarter span gives moment span/8 at midspan, a lower bound.
    assert!(m.value >= span / 8.0);
    let spacing = f64::from_bits((1023_u64 + 599) << 52);
    assert!(moving_max_moment(8.0_f64, &[0.0, 0.0, 1.0], &[spacing, spacing]).is_ok());
}
