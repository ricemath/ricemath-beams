Implement the MATLAB error forms and fixture replay within the authorized scope.
Read the repository rules and existing binding before making changes.
Write error tests first, then repair the helper/gateway only as needed.
Run focused Octave checks and the project gate; record replay counts and timing.
Added error-detail checks first; initial Octave run fails because the MEX has not been built. The inherited producer omits twelve supplemental fixture files and default detail columns; extend it without changing the wasm protocol.
Focused Octave error tests pass (4/4) after building the C library and MEX. Found a protected-path blocker: four supplemental fixture families lack C exports and MATLAB wrappers; recorded two scope options in NEEDS_OWNER.json. Running the required gate before stopping.
Enhanced tests now check all three core error kinds in f64 and f32, full status codes, present/absent detail fields, and matching thrown identifiers/messages. Focused Octave tests pass 4/4; complete replay remains blocked on the missing C API bindings.
The new error tests also pass miss_hit style, lint and metric checks. The full gate is still in progress; no protected implementation paths have been edited.
