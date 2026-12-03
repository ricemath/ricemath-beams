# Changelog

## Unreleased

- C library `capi/` (static and shared library, header `capi/include/ricemath_beams.h`, every public item in f64 and f32, not published).
- WebAssembly module `wasm/` and JavaScript wrapper `wasm/js/` (`@ricemath/beams`, private, not published); every fixture row replays under Node with the bits of the native build.
- Python package `python/ricemath_beams/` (ctypes over the C library, not published), thread test, checked example and `docs/python.md`.

## 0.1.0 (not yet published)

- Shared API: sealed `Float` for f32 and f64 with libm, checked inputs and `Error`, `Beam` and
  `ClosedFormExtremes`, `Response`, `Reactions`, `Extreme`, `Extremes`, `Load`, `Supports`, `MovingMoment`,
  `SpanLoad` and `SpanEnds`; consistent sign rules, no allocation, no unsafe code and optional `no_std`.
- Simple spans: `SimplePoint`, `SimpleUniform`, `SimplePartialUniform`, `SimpleTriangular`, `SimpleCouple`
  and `SimpleEndMoments`.
- Cantilevers: `CantileverPoint`, `CantileverUniform`, `CantileverEndCouple`, `CantileverPartialUniform`
  and `CantileverTriangular`.
- Other supports: `FixedPoint`, `FixedUniform`, `ProppedPoint`, `ProppedUniform`, `OverhangPoint` and
  `OverhangUniform` (one right overhang).
- `LoadedBeam` superposes point forces, couples and linear distributed loads on simple-simple,
  fixed-free, fixed-fixed and fixed-simple spans. `search_extremes` finds bounded extreme values;
  applicable beam types also provide closed-form extremes.
- Simple-span influence lines: `influence_reaction_a`, `influence_reaction_b`, `influence_shear` and
  `influence_moment`. Moving axle trains: `moving_max_moment_at` and `moving_max_moment`.
- Continuous beams by the three-moment equation: `continuous_span_ends` and `continuous_at`, with a
  uniform load and one point force per span. Continuous-beam extremes are outside this release.
- All public beam types and functions are re-exported at the crate root.
- Generated f64/f32 fixtures checked against an 80-digit mpmath oracle (O), independent exact rational
  integration/statics (S), coarse numpy finite differences (X, beam types) and Rust properties (P).
  [The validation report](docs/validation-report.json) records route O errors; the gate reproduces and
  compares it, verifies fixture hashes and specs, and checks default and no-default-feature builds.
- Version 0.1.0 and the [owner release checklist](docs/release-checklist-0.1.md); `publish = false` remains
  in place. Nothing has been published.
