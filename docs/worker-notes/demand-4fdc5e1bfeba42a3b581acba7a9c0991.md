Plan: write tools/matlab/gen_mex.py (header parser, table + wrappers), matlab/src/mex_core.c, ricemath_beams_call.m, miss_hit.cfg, tests, gate steps, AGENTS item.
Bound in part 1: the functions with scalar inputs only (6 influence functions, f64 and f32 exports = 12 C exports); beam, array and slice forms are listed by --list-skipped.
This host has no Octave or mkoctfile: steps (c) and (d) are SKIPPED here; I check the C with a stub mex.h outside the repo.
