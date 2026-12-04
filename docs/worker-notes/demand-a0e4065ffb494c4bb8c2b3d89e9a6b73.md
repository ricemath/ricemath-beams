Implement the six MATLAB slice and buffer wrappers within the named paths.
Write failing shape tests first, then extend the generator and MEX conversion helpers.
Verify generated output, focused Octave tests, and the declared project gate.
Base generator also skips beam and loaded-beam exports; a general header adapter will cover them to satisfy the empty skipped list.
Wrote failing tests first (0/7 on base); generated adapters now marshal slices and Nx4 span records, with bounded caller buffers.
Focused Octave run: scalar tests 5/5, initial shape tests 6/7; investigating the remaining error identifier and generating complete Rust bit expectations.
Focused tests now pass 12/12. Refactoring gateway to meet cognitive complexity checks and removing redundant generated casts.
