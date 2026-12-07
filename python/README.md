# pyrmbeams

Python package of the ricemath-beams Rust core. The wheel holds the C library of the crate and calls it
through `ctypes`; it has no runtime dependency.

```sh
pip install pyrmbeams
```

```python
import pyrmbeams
```

Each function has an f64 form and an f32 form with the suffix `_f32`. The results have the bits of the Rust
core. See `docs/python.md` of the repository for the API.

Licensed under MIT OR Apache-2.0.
