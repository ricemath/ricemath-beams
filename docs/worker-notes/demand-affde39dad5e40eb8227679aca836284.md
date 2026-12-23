I will inspect the merged Python and R uncertainty bindings against the work packet.
I will preserve plain-call behavior and use the C propagation interface for uncertainty.
I will fix gaps with focused tests, then run the declared project gate.
The merged base has the C propagation ABI but no Python or R uncertainty dispatch. Added failing Python correlation, diagnostics and oracle tests before implementation.
Python shared-input and diagnostic tests pass; corrected the oracle test to build the full correlation matrix. Implemented R S3 propagation and per-field unavailable metadata.
