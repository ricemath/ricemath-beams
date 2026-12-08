# Milestone BEAMS-MS-RELEASE-ed5943e7: Release: the next version

- BEAMS-NPM-PACKAGE-AND-TRUSTED-PUBLISH-JOB | npm package @ricemath/beams: ship the .wasm, load() with no argument, npm publish job (trusted publishing) | e826b1ae738e9292be615f31e123b3596c449fe6
- BEAMS-PYTHON-PYO3-PYRMATHBEAMS | Python pyrmathbeams by pyo3: a compiled module with the same names as the ctypes package, inside the same wheel | none (closed without a recorded merge)
  - BEAMS-PYTHON-PYO3-PYRMATHBEAMS-1 | pyrmathbeams pyo3 (a): Cargo package python/pyo3 and exception classes | 601bda19ba3a2b14436c37417fcdbab5f9670dfe
    - BEAMS-PYTHON-WHEEL-PYRMATHBEAMS | Python wheel pyrmathbeams: the Rust C library inside a platform wheel, import package pyrmathbeams, gate step, wheel workflow | ba255c187557b90f8c10809ff6af568d8f25ca7b
  - BEAMS-PYTHON-PYO3-PYRMATHBEAMS-2 | pyrmathbeams pyo3 (b): every public ctypes function in the pyo3 module, by source module | 60ede800f06f7935356e2ea0e91e01ce10c5d6ca
  - BEAMS-PYTHON-PYO3-PYRMATHBEAMS-3 | pyrmathbeams pyo3 (c): replay, maturin wheel switch, CI workflow and docs | 2e8f8fb767f65a60970f6e49838378e7b1f10a18
