Plan: add sdist and free-threaded (cp313t, cp314t) jobs to both wheel workflows; publish job stays unchanged.
The pyo3 crate gets an `abi3` default feature so free-threaded builds can drop abi3; gil_used=false only behind feature `free-threaded`.
Pyodide is left out with the reason in docs/python-notes.md (pins cannot be read offline).
A Rust contract test reads the workflows. README gets the platform table.
Done so far: Cargo feature split (cargo check passes), 4-thread test. Next: workflow jobs, docs, contract test, gate.
