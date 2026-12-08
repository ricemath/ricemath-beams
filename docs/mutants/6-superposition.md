Mutants not caught before this row: 2; killed by this row: 0; listed as equivalent: 2.

# Equivalent mutants of `src/superposition.rs`

Source of the list: cargo-mutants 27.1.0 at commit 4a6dd911ce. Both mutants are in `LoadedBeam::terms`.

| Location | Mutation | Why no test can see it |
|---|---|---|
| `src/superposition.rs:138:23` (`LoadedBeam::terms`, `Load::Point` arm) | `p * bracket(x, a, 0)` to `p / bracket(x, a, 0)` | The arm returns early when `x < a`, and every caller passes a finite `x` (`check_at` and `check_positive` reject NaN), so `bracket(x, a, 0)` is exactly `1` here, and IEEE 754 gives `p * 1 == p / 1` bit for bit for every finite `p`. |
| `src/superposition.rs:149:24` (`LoadedBeam::terms`, `Load::Couple` arm) | `-m * bracket(x, a, 0)` to `-m / bracket(x, a, 0)` | The arm returns early when `x < a`, and every caller passes a finite `x` (`check_at` and `check_positive` reject NaN), so `bracket(x, a, 0)` is exactly `1` here, and IEEE 754 gives `-m * 1 == -m / 1` bit for bit for every finite `m`. |

## The code facts

- `src/singularity.rs` `bracket`: for `n = 0` it returns `T::ONE` when `x >= a` and `T::ZERO` otherwise (also for a NaN).
- `LoadedBeam::terms` is private. Its only caller is `LoadedBeam::sums`, called with `self.length` (checked by
  `check_positive`: finite and greater than 0) or with the `x` of `Beam::at` (checked first by `check_at`:
  finite and inside the beam). Load positions are checked finite by `check_position` in `LoadedBeam::new`.
- So `bracket(x, a, 0)` can be `0` only for a NaN `x`, which no public path can pass. A unit test that calls
  `terms` with a NaN `x` would tell the mutants apart, but it would fix a value for an input that the crate
  rejects, so this row does not add one.
