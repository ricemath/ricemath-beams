Implement the six MATLAB slice and buffer wrappers within the named paths.
Write failing shape tests first, then extend the generator and MEX conversion helpers.
Verify generated output, focused Octave tests, and the declared project gate.
Base generator also skips beam and loaded-beam exports; a general header adapter will cover them to satisfy the empty skipped list.
Wrote failing tests first (0/7 on base); generated adapters now marshal slices and Nx4 span records, with bounded caller buffers.
Focused Octave run: scalar tests 5/5, initial shape tests 6/7; investigating the remaining error identifier and generating complete Rust bit expectations.
Focused tests now pass 12/12. Refactoring gateway to meet cognitive complexity checks and removing redundant generated casts.
- 2026-12-04T05:49:01Z launcher: no commit for 60 s; 366 s elapsed. Files changed so far: docs/worker-notes/demand-a0e4065ffb494c4bb8c2b3d89e9a6b73.md, matlab/generated/+ricemath/+beams/at.m, matlab/generated/+ricemath/+beams/continuous_at.m, matlab/generated/+ricemath/+beams/continuous_extremes.m, matlab/generated/+ricemath/+beams/continuous_span_ends.m, matlab/generated/+ricemath/+beams/extremes.m, matlab/generated/+ricemath/+beams/loaded_at.m, matlab/generated/+ricemath/+beams/loaded_extremes.m, matlab/generated/+ricemath/+beams/loaded_reactions.m, matlab/generated/+ricemath/+beams/moving_max_moment.m, matlab/generated/+ricemath/+beams/moving_max_moment_at.m, matlab/generated/+ricemath/+beams/reactions.m.
