Plan: add stiffness_solve/stiffness_at to the Ada crate (native port of src/stiffness.rs) and the Perl dist
(FFI over capi rm_beams_stiffness_*), with tests replaying tests/data/stiffness.tsv for Rust agreement.
Why: x42 doc lists both as built; Ada and Perl lack them.
- 2026-12-17T01:00:56Z launcher: no commit for 60 s; 91 s elapsed. Files changed so far: docs/worker-notes/demand-e1a8fcaf42a748bead49132a66ae62a1.md.
- Ada stiffness package and tests written; next: build fixes, then Perl.
- Perl stiffness added; next: docs/ada.md, docs/perl.md, gate.
- 2026-12-17T01:06:04Z launcher: no commit for 61 s; 399 s elapsed. Files changed so far: ada/src/ricemath_beams-stiffness.adb, ada/src/ricemath_beams-stiffness.ads, ada/src/ricemath_beams.ads, ada/tests/stiffness_tests.adb, ada/tests/test_main.adb, docs/ada.md, docs/expansion/x42-general-stiffness-method-for.md, docs/perl.md, docs/worker-notes/demand-e1a8fcaf42a748bead49132a66ae62a1.md, perl/MANIFEST, perl/lib/Math/RiceMath/Beams.pm, perl/lib/Math/RiceMath/Beams/FFI.pm.
- 2026-12-17T01:07:05Z launcher: no commit for 60 s; 460 s elapsed. Files changed so far: ada/src/ricemath_beams-stiffness.adb, ada/src/ricemath_beams-stiffness.ads, ada/src/ricemath_beams.ads, ada/tests/stiffness_tests.adb, ada/tests/test_main.adb, docs/ada.md, docs/expansion/x42-general-stiffness-method-for.md, docs/perl.md, docs/worker-notes/demand-e1a8fcaf42a748bead49132a66ae62a1.md, perl/MANIFEST, perl/lib/Math/RiceMath/Beams.pm, perl/lib/Math/RiceMath/Beams/FFI.pm.
