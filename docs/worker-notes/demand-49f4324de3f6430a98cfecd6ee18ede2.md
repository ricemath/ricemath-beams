I will check the existing benchmark program, measured document, and README against the task.
The benchmark document lists four batch functions, so the no-function exception does not apply.
I will preserve the plan and implementation scope, add only necessary checks or fixes, and run the project gate.
The two benchmark document tests pass. The merged program and README meet the listed criteria; the full gate is now running to check lint and integration requirements.
The gate passed prerequisite, formatting, fixture-integrity, specification, and initial Rust lint checks. It is checking the C interface; no source change has been needed yet.
The workspace Rust tests pass, including benchmark-table and README checks. The gate continues through doctests and SIMD configurations.
