//! Plain point-load calls, no harness and no dependency.
//! Run: `nice -n 10 cargo bench --offline --locked -j 2 --bench plain_calls`.
use core::hint::black_box;
use ricemath_beams::{Beam, SimplePoint};
use std::io::Write;
use std::time::Instant;

const CALLS: u32 = 1_000_000;

fn best_ns(mut call: impl FnMut()) -> f64 {
    // Warm code and data before collecting five samples.
    for _ in 0..10_000 {
        call();
    }
    let mut best = f64::MAX;
    for _ in 0..5 {
        let start = Instant::now();
        for _ in 0..CALLS {
            call();
        }
        best = best.min(start.elapsed().as_secs_f64() * 1e9 / f64::from(CALLS));
    }
    best
}

fn main() -> Result<(), Box<dyn core::error::Error>> {
    let mut out = std::io::stdout().lock();
    macro_rules! measure {
        ($t:ty) => {{
            let beam = SimplePoint::<$t>::new(10.0, 3.25, 7.5)?;
            let reaction_ns = best_ns(|| {
                let _ = black_box(black_box(&beam).reactions());
            });
            let at_ns = best_ns(|| {
                let _ = black_box(black_box(&beam).at(
                    black_box(4.25),
                    black_box(2100.0),
                    black_box(3.5),
                ));
            });
            writeln!(
                out,
                "SimplePoint::reactions {} {reaction_ns:.2} ns/call",
                stringify!($t)
            )?;
            writeln!(out, "SimplePoint::at {} {at_ns:.2} ns/call", stringify!($t))?;
        }};
    }
    measure!(f64);
    measure!(f32);
    Ok(())
}
