Previously not caught: 15; killed by this row: 12; equivalent: 3.

The locations below identify the original production expressions; additions are confined to
Rust tests. The integration tests are in `tests/mutants_2_search_superposition.rs`;
private helper tests are in the corresponding module's `mutant_tests` module.

| Location | Mutation | Result and checkable reason |
|---|---|---|
| `cantilever_distributed.rs:99`, `CantileverPartialUniform::at` | `<` to `<=` | Killed by `partial_load_start_preserves_exact_cantilever_slope`: at the load start the alternate expression rounds the exact slope -3/50 differently. |
| `overhang.rs:111`, `OverhangPoint::extremes` | `>` to `>=` | Killed by `underflowed_overhang_tie_chooses_smaller_position`: both candidate magnitudes underflow to zero and the midpoint must win the position tie. |
| `search.rs:131`, `search_extremes` | `>` to `>=` | Killed by `zero_couple_has_only_one_side_evaluation`: a zero couple needs one evaluation after the 65 grid points, rather than two. |
| `search.rs:156`, `offer` | `<` to `<=` | Killed by `equal_position_keeps_the_first_sign`: equal magnitudes at the same position retain the first value's sign. |
| `search.rs:170`, `strict_sign` | reference `>` to `>=` | Equivalent: every caller supplies a nonzero reference, either guarded `fa` or guarded `fb` in `bisect`, so equality with zero is unreachable. |
| `search.rs:171`, `strict_sign` | value `>` to `>=` | Killed by `zero_is_never_a_strict_sign_match`: neither signed zero strictly matches a positive reference. |
| `search.rs:173`, `strict_sign` | value `<` to `<=` | Killed by `zero_is_never_a_strict_sign_match`: neither signed zero strictly matches a negative reference. |
| `search.rs:198`, `bisect` | `>` to `>=` | Killed by `adjacent_endpoints_need_no_bisection_evaluations`: a midpoint rounded to the left endpoint cannot trigger another evaluation. |
| `search.rs:198`, `bisect` | `&&` to `\|\|` | Killed by `adjacent_endpoints_need_no_bisection_evaluations`: a midpoint must be strictly inside both ends before an evaluation. |
| `search.rs:198`, `bisect` | `<` to `<=` | Killed by `adjacent_endpoints_need_no_bisection_evaluations`: a midpoint rounded to the right endpoint cannot trigger another evaluation. |
| `simple_distributed.rs:99`, `SimplePartialUniform::at` | `<` to `<=` | Killed by `partial_load_start_preserves_exact_simple_deflection`: at the load start the alternate expression rounds the exact deflection -31/3000 differently. |
| `superposition.rs:138`, `LoadedBeam::terms` | `*` to `/` | Equivalent: the preceding `x < a` guard leaves only `x >= a`, where `bracket(x,a,0)` is exactly one for the validated finite positions. |
| `superposition.rs:149`, `LoadedBeam::terms` | `*` to `/` | Equivalent: the couple's preceding `x < a` guard likewise makes `bracket(x,a,0)` exactly one, preserving even the sign of zero. |
| `superposition.rs:152`, `LoadedBeam::terms` | `<` to `<=` | Killed by `negative_distributed_terms_keep_their_zero_sign_at_start`: negative intensity and gradient produce negative zero terms at equality, while the early return produces positive zeros. |
| `types.rs:194`, `Response::checked` | `&&` to `\|\|` | Killed by `checked_response_rejects_each_nonfinite_field`: independently nonfinite fields must each return `NoValue` even when the others are finite. |

The rational expected values follow exact integration, not sampled implementation results.
For the cantilever, the force is one at centroid two, so integrating moment `x-2`
over `[0,1]` with `EI=25` gives slope `-3/50`. For the simple span, integrating
`M=(3/2)x - <x-1>^2/2 + <x-4>^2/2` with zero endpoint deflections gives
`EI*y(1)=-31/8`, hence `y(1)=-31/3000` for `EI=375`.

Validation uses cargo-mutants 27.1.0 with two jobs to respect the repository CPU limit.
The unrestricted six-file command finds 1,749 candidates; its initial sweep was interrupted
to prioritize the 15 assigned mutations within the session budget. A location-and-operator
filter selected exactly those 15: 12 caught, three MISSED (the equivalent entries above),
and no timeouts. All nine new tests pass in 0.00 seconds in their test binaries. Full-sweep verification
remains outstanding; this report does not claim coverage of additional surviving mutants.

`tools/gate.sh` exited 0 and ended with `GATE GREEN`. The sandbox requires writable
lint caches, supplied only for the command as `XDG_CACHE_HOME="$PWD/target/cache"`
and `GOLANGCI_LINT_CACHE="$PWD/target/cache/golangci-lint"`; no configuration file changed.
