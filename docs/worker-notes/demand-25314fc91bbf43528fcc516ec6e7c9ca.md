Plan: read AGENTS.md, check missing fns per language (ada, excel, perl, excel-xll), add. Start 07:50:31
read perl module; adding loaded_* to Beams.pm
perl done (committed, untestable: no FFI::Platypus). next: perl tests, then ada
ada: Rust LoadedBeam port needed (no beam types in ada). reading superposition.rs
ada: writing ricemath_beams-superposition.ads/.adb + test; then excel, xll
ada pkg built ok; writing ada/tests/superposition_tests.adb
ada: loaded beams test passes; doc test needs Loaded_* in docs/ada.md. next docs, excel, xll
ada done. next excel (wasm has loadedAt etc)
ada docs done (doc test needs gate-made example file). excel: adding to functions.ts
excel code+tests committed; next excel docs, xll
xll: reading xll.c (turn ~44), need loaded_x3, reactions, extremes_U
xll: adding plain reactions+loaded_* only; _U forms likely left PARTIAL (turn 47)
xll plain fns committed, syntax ok; next docs+changelog, _U PARTIAL
docs done; checking page tools, then final
final: perl/ada/excel/xll plain done; xll reactions_U and extremes_U open; gate not run
