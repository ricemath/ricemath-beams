# Compare language APIs with the C headers after the C shared library has been built.
step "Language functions: regression tests, mutation self-test, parity and shared-library exports"
node --test tests/language_functions.mjs
ruff check --config tools/lint/ruff.toml tools/check_language_functions.py
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
python3 -I tools/check_language_functions.py --exports target/release/libricemath_beams_capi.so
