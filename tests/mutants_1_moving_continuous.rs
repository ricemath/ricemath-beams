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
