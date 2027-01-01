# Copyright (c) 2026 Kevin J. Rice
"""Check the generator runner shared by the C and Python number forms."""

import runpy
import sys
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[2]


@pytest.mark.parametrize("language", ["C", "Python"])
@pytest.mark.parametrize(
    ("present", "check", "expected"),
    [("current", True, 0), ("stale", True, 1), (None, True, 1), (None, False, 0)],
)
def test_shared_generator_runner(
    tmp_path: Path,
    monkeypatch: pytest.MonkeyPatch,
    capsys: pytest.CaptureFixture[str],
    language: str,
    present: str | None,
    check: bool,
    expected: int,
) -> None:
    """Given generated text, when writing or checking, then both languages preserve the contract."""
    runner = runpy.run_path(str(ROOT / "tools/gen_c_number_forms.py"))["main"]
    monkeypatch.setitem(runner.__globals__, "ROOT", tmp_path)
    monkeypatch.setattr(sys, "argv", ["generator", "--check"] if check else ["generator"])
    target = tmp_path / "generated.txt"
    if present is not None:
        target.write_text(present, encoding="utf-8")
    assert runner({target: "current"}, language=language) == expected
    output = capsys.readouterr().out
    assert output.startswith(language + " number forms")
    if expected:
        assert "stale: generated.txt" in output
    if check and present is None:
        assert not target.exists()
    else:
        assert target.read_text(encoding="utf-8") == (present if check else "current")
