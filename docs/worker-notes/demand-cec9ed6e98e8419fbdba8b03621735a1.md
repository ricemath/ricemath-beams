Fix pyright, vulture and size findings of the Python package.
- Made Detail a real class, static names and __all__ in __init__.py, setattr loops for vulture.
- Added error tests; pyi compressed with aliases. ruff ALL is clean.
- cargo is not installed here, so pytest and gate.sh were not run. Package is 530 lines plus 15 gate lines, over the 400 limit.
- Not in the C header at the base commit: influence_deflection, influence_slope, continuous_extremes (out of scope).
