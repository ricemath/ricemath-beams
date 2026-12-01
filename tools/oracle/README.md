# tools/oracle

The Python tool that makes the fixtures. It needs mpmath, sympy and numpy (system Python is enough; no virtual
environment). The gate does not run it; it checks its output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `gen_fixtures.py` | Writes `tests/fixtures/beams.tsv`, `beams_f32.tsv` and `MANIFEST`. It makes the rows, the scale and the tolerance factor k by the rules in the file header, and stops when route O and route S differ. It also checks that the textbook form with `L^2 - b^2 - x^2` fails rows of `simple_point`, that the bounded search in numpy floats reaches every `extremes` row, and the coarse route X. |
| `formulas.py` | The checked form of every item: the closed forms in the ratio and factor form of design point B5 (one function for mpmath and for numpy), the superposition engine, the influence lines, the moving load rules, the three-moment equation, the bounded search, the input rules and the input sets. A row writes its Rust code as a mirror of its form here. |
| `exact.py` | Route S: a beam solved by exact piecewise integration with sympy rationals. It uses no closed form of a beam case. |

Run from the repository root (about 1 minute):

```
nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

The option `--summary PATH` writes the row counts and the k values as JSON.
The option `--density K` (a positive integer, default 1) adds points between the existing samples while keeping the original points and the same oracle checks and tolerance rules.
For `K > 1`, `--out DIR` is required and must point outside `tests/fixtures/`, for example `nice -n 10 python3 -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD --density 10 --out target/dense-fixtures`.

A change of one of the three Python files changes its sha256 in `MANIFEST`, so the gate fails until the
generator is run again. Function rows do not run it and do not edit this directory.
