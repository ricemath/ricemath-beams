//! Boundary regressions for search evaluation counts and rounded load transitions.

use core::cell::Cell;
use ricemath_beams::{Beam, Error, Reactions, Response, search_extremes};

struct CountingBeam {
    calls: Cell<u32>,
}

impl Beam<f64> for CountingBeam {
    fn length(&self) -> f64 {
        1.0
    }

    fn reactions(&self) -> Result<Reactions<f64>, Error> {
        Ok(Reactions {
            force_a: 0.0,
            force_b: 0.0,
            moment_a: 0.0,
            moment_b: 0.0,
        })
    }

    fn at(&self, _x: f64, _e: f64, _i: f64) -> Result<Response<f64>, Error> {
        self.calls.set(self.calls.get() + 1);
        Ok(Response {
            shear: 0.0,
            moment: 0.0,
            slope: 0.0,
            deflection: 0.0,
        })
    }
}

#[test]
fn zero_couple_has_only_one_side_evaluation() {
    // Given a flat response, when the couple is at zero, then only the 65 grid
    // points and the couple itself are evaluated: no negative-side candidate exists.
    let beam = CountingBeam {
        calls: Cell::new(0),
    };
    let extremes = search_extremes(&beam, 1.0, 1.0, &[0.0]).unwrap();
    assert_eq!(beam.calls.get(), 66);
    assert_eq!(extremes.moment.x.to_bits(), 0.0_f64.to_bits());
}

#[test]
fn partial_load_start_preserves_exact_cantilever_slope() {
    // Given w=1/2 on [1,3], the moment on [0,1] is x-2.
    // When evaluated at 1 with EI=25, its integral gives slope -3/50.
    let beam = ricemath_beams::CantileverPartialUniform::new(5.0_f64, 1.0, 3.0, 0.5).unwrap();
    let response = beam.at(1.0, 5.0, 5.0).unwrap();
    assert_eq!(response.slope.to_bits(), (-3.0_f64 / 50.0).to_bits());
}

#[test]
fn partial_load_start_preserves_exact_simple_deflection() {
    // Given w=1 on [1,4] of a span 5, symmetry gives reactions 3/2.
    // Integrating M=(3/2)x - <x-1>^2/2 + <x-4>^2/2 with y(0)=y(5)=0
    // gives EI*y(1)=-31/8; when EI=375, then y(1)=-31/3000.
    let beam = ricemath_beams::SimplePartialUniform::new(5.0_f64, 1.0, 4.0, 1.0).unwrap();
    let response = beam.at(1.0, 15.0, 25.0).unwrap();
    assert_eq!(
        response.deflection.to_bits(),
        (-31.0_f64 / 3000.0).to_bits()
    );
}

#[test]
fn underflowed_overhang_tie_chooses_smaller_position() {
    // Given the least positive overhang, both deflection magnitudes round to zero.
    // When they tie, then the interior point precedes the tip (design point B6).
    let beam = ricemath_beams::OverhangPoint::new(1.0_f64, f64::from_bits(1), 1.0).unwrap();
    let extremes = ricemath_beams::ClosedFormExtremes::extremes(&beam, 1.0, 1.0).unwrap();
    assert_eq!(extremes.deflection.value.to_bits(), 0.0_f64.to_bits());
    assert_eq!(
        extremes.deflection.x.to_bits(),
        (1.0 / libm::sqrt(3.0)).to_bits()
    );
}
