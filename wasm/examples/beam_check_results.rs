//! Native results of `beam_check` for `wasm/tests/beam_check.mjs`, one JSON array per precision:
//! the hex bits of the eleven values of each worked example (the span ratio is NaN when absent).

use ricemath_beams::Float;
use ricemath_beams::whole_task::{BeamCase, beam_check};
use std::io::Write;

macro_rules! precision {
    ($t:ty) => {{
        let n = |v: f64| <$t as Float>::from_f64(v);
        let examples = [
            (
                6.0,
                BeamCase::SimpleUniform { w: n(10000.0) },
                (210e9, 8.356e-5, 0.15),
            ),
            (
                2.0,
                BeamCase::CantileverPoint {
                    a: n(2.0),
                    p: n(5000.0),
                },
                (11e9, 0.1 * 0.2 * 0.2 * 0.2 / 12.0, 0.1),
            ),
        ];
        let mut values = Vec::new();
        for (length, case, (e, i, fibre)) in examples {
            let c = beam_check(n(length), case, n(e), n(i), n(fibre)).unwrap();
            values.extend([
                c.reactions.force_a,
                c.reactions.force_b,
                c.reactions.moment_a,
                c.reactions.moment_b,
                c.largest_shear,
                c.extremes.moment.value,
                c.extremes.moment.x,
                c.extremes.deflection.value,
                c.extremes.deflection.x,
                c.stress,
                c.span_ratio.unwrap(),
            ]);
        }
        values
            .iter()
            .map(|&v| format!("{:016x}", f64::from(v).to_bits()))
            .collect::<Vec<_>>()
    }};
}

fn main() -> std::io::Result<()> {
    let (double, single) = (precision!(f64), precision!(f32));
    writeln!(
        std::io::stdout(),
        "{{\"f64\":{double:?},\"f32\":{single:?}}}"
    )
}
