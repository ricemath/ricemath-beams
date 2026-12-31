# Check assistant metadata through the same compiled C library as the Python step.
step "Assistant: descriptions, executable examples, question search and installed wheel resource"
ruff check --config tools/lint/ruff.toml tools/check_assistant.py
export PYTHONPATH=python PYTHONDONTWRITEBYTECODE=1
export RICEMATH_BEAMS_LIB="$PWD/target/release/libricemath_beams_capi.so"
python3 tools/check_assistant.py pyrmathbeams --self-test
python3 tools/check_assistant.py pyrmathbeams
node --test tests/assistant.mjs
# Use the wheel environment made by the Python step, without the source package or C override.
env -u PYTHONPATH -u RICEMATH_BEAMS_LIB \
    ASSISTANT_PYTHON="$PWD/target/wheel-venv/bin/python" node --test tests/assistant.mjs
