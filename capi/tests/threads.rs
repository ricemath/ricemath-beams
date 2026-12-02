//! Replay C calls concurrently and compare each thread's results and error codes.
use ricemath_beams_capi::*;
use std::thread;

macro_rules! thread_helpers {
    () => {
        struct Row {
            kind: usize,
            label: String,
            ctor: Vec<f64>,
            call: Vec<f64>,
        }

        fn count(v: f64) -> usize {
            v.to_string().parse().unwrap()
        }

        fn numbers(s: &str) -> Vec<f64> {
            if s == "-" {
                return Vec::new();
            }
            s.split(',').map(|v| v.parse().unwrap()).collect()
        }

        fn rows() -> Vec<Row> {
            include_str!("../../tests/fixtures/beams.tsv")
                .lines()
                .filter_map(|line| {
                    if line.starts_with('#') || line.starts_with("function\t") {
                        return None;
                    }
                    let f: Vec<_> = line.split('\t').take(4).collect();
                    let kind = match (f[0], f[1]) {
                        ("simple_point", "at") => 0,
                        ("loaded_beam_supports", "at") => 1,
                        ("moving_max_moment", "value") => 2,
                        _ => return None,
                    };
                    let (ctor, call) = f[3].split_once(';').unwrap();
                    Some(Row {
                        kind,
                        label: format!("{} {} case {}", f[0], f[1], f[2]),
                        ctor: numbers(ctor),
                        call: numbers(call),
                    })
                })
                .collect()
        }

        fn evaluate(row: &Row) -> (i32, Vec<u64>, RmBeamsErrorDetail) {
            let mut detail = fault_of(
                &ricemath_beams::Error::LengthMismatch {
                    name: "old",
                    expected: 9,
                    found: 8,
                },
                &["old"],
            )
            .detail();
            let (c, call) = (&row.ctor, &row.call);
            let mut response = RmBeamsResponse::default();
            let (status, bits) = if row.kind == 2 {
                let (n, ns) = (count(c[1]), count(c[2]));
                assert_eq!(c.len(), 3 + n + ns);
                let (axles, spacings) = c[3..].split_at(n);
                let mut out = RmBeamsMovingMoment::default();
                // SAFETY: slices have their stated counts and out is separate and writable.
                let status = unsafe {
                    rm_beams_moving_max_moment(
                        c[0],
                        axles.as_ptr(),
                        n,
                        spacings.as_ptr(),
                        ns,
                        &raw mut out,
                        &raw mut detail,
                    )
                };
                (
                    status,
                    [out.value, out.section, out.front]
                        .map(f64::to_bits)
                        .to_vec(),
                )
            } else {
                let status = if row.kind == 0 {
                    let raw = RmBeamsBeam {
                        kind: RM_BEAMS_SIMPLE_POINT,
                        args: [c[0], c[1], c[2], 0.0],
                    };
                    // SAFETY: raw and response are separate live records of the expected types.
                    unsafe {
                        rm_beams_at(
                            &raw const raw,
                            call[0],
                            call[1],
                            call[2],
                            &raw mut response,
                            &raw mut detail,
                        )
                    }
                } else {
                    let loads: Vec<_> = c[3..]
                        .chunks_exact(5)
                        .map(|v| RmBeamsLoad {
                            kind: u32::try_from(count(v[0])).unwrap(),
                            args: [v[1], v[2], v[3], v[4]],
                        })
                        .collect();
                    assert_eq!(loads.len(), count(c[2]));
                    let raw = RmBeamsLoadedBeam {
                        length: c[1],
                        supports: u32::try_from(count(c[0])).unwrap(),
                        loads: loads.as_ptr(),
                        count: loads.len(),
                    };
                    // SAFETY: raw borrows live loads; response is separate, aligned and writable.
                    unsafe {
                        rm_beams_loaded_at(
                            &raw const raw,
                            call[0],
                            call[1],
                            call[2],
                            &raw mut response,
                            &raw mut detail,
                        )
                    }
                };
                (
                    status,
                    [
                        response.shear,
                        response.moment,
                        response.slope,
                        response.deflection,
                    ]
                    .map(f64::to_bits)
                    .to_vec(),
                )
            };
            thread::yield_now();
            (status, bits, detail)
        }
    };
}

// Given a sequential baseline, when four threads replay shifted rows five times, then codes and bits agree.
#[test]
fn concurrent_fixture_calls_match_sequential_results() {
    thread_helpers!();
    let rows = rows();
    for kind in 0..3 {
        assert!(rows.iter().any(|r| r.kind == kind));
    }
    let baseline = thread::scope(|scope| {
        scope
            .spawn(|| rows.iter().map(evaluate).collect::<Vec<_>>())
            .join()
            .unwrap()
    });
    assert!(baseline.iter().any(|r| r.0 == 0));
    assert!(baseline.iter().any(|r| r.0 != 0));
    thread::scope(|scope| {
        for worker in 0..4 {
            let (rows, baseline) = (&rows, &baseline);
            scope.spawn(move || {
                for round in 0..5 {
                    for step in 0..rows.len() {
                        let index = (step + worker * rows.len() / 4) % rows.len();
                        let got = evaluate(&rows[index]);
                        assert_eq!(
                            got, baseline[index],
                            "worker {worker} round {round} {}",
                            rows[index].label
                        );
                    }
                }
            });
        }
    });
    println!("{} rows, 4 threads, 5 repeats each", rows.len());
}

// Given a code from an ended thread, when another call intervenes, then decoding preserves its argument.
#[test]
fn error_code_moves_between_threads() {
    let (code, detail) = thread::spawn(|| {
        let mut detail = fault_of(&ricemath_beams::Error::NoValue { reason: "old" }, &[]).detail();
        let beam = RmBeamsBeam {
            kind: 0,
            args: [4.0, 1.0, 3.0, 0.0],
        };
        let mut out = RmBeamsResponse::default();
        // SAFETY: beam and out are live, aligned, separate records.
        let code = unsafe {
            rm_beams_at(
                &raw const beam,
                -1.0,
                2.0,
                3.0,
                &raw mut out,
                &raw mut detail,
            )
        };
        (code, detail)
    })
    .join()
    .unwrap();
    thread::spawn(move || {
        let saved = detail;
        let mut own = detail;
        assert_eq!(
            // SAFETY: null output is rejected before access.
            unsafe {
                rm_beams_influence_reaction_a(4.0, 1.0, core::ptr::null_mut(), &raw mut own)
            },
            772
        );
        assert_eq!(own.code, 772);
        let expected = fault_of(
            &ricemath_beams::Error::InvalidInput {
                name: "x",
                reason: "must be finite and inside the beam",
            },
            &["beam", "x", "e", "i", "out"],
        )
        .detail();
        assert_eq!(detail, expected);
        assert_eq!(saved, detail);
        assert_eq!((own.set, own.expected, own.found, own.index), (0, 0, 0, 0));
        assert_eq!(rm_beams_error_kind(code), 1);
        // SAFETY: decoding returns a static nul-terminated string.
        let name = unsafe { core::ffi::CStr::from_ptr(rm_beams_error_kind_name(code)) };
        assert_eq!(name.to_bytes(), b"invalid_input");
        assert_eq!((code >> 8) - 1, 1);
    })
    .join()
    .unwrap();
}
