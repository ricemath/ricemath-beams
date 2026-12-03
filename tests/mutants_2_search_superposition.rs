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
