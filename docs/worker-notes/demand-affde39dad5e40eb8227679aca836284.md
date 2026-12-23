I will inspect the merged Python and R uncertainty bindings against the work packet.
I will preserve plain-call behavior and use the C propagation interface for uncertainty.
I will fix gaps with focused tests, then run the declared project gate.
The merged base has the C propagation ABI but no Python or R uncertainty dispatch. Added failing Python correlation, diagnostics and oracle tests before implementation.
Python shared-input and diagnostic tests pass; corrected the oracle test to build the full correlation matrix. Implemented R S3 propagation and per-field unavailable metadata.
Focused Python tests now pass including the full oracle influence matrix. R numeric regression tests pass; test S3 methods needed explicit registration to be visible inside the package namespace. Gate started.
Python and R focused suites pass. Added optional-protocol stubs and user examples; kept the ctypes numeric body on its existing path with exception-only dispatch.
The numerical-search nominal values now stay separate from closed-form gradients, so uncertainty does not change plain search result bits. User examples and existing documentation checks pass.
Added bit checks for exact measured inputs and numerical-search outputs in both precisions, plus invalid-deviation checks and R oracle correlation replay.
R oracle replay and exact-search nominal tests pass (142 assertions total with existing tests). Python now covers f32/f64 exact measured bits and invalid standard deviations.
