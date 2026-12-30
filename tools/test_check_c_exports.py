"""Unit tests for the header reader of tools/check_c_exports.py (standard library only).

Run: python3 -I tools/test_check_c_exports.py
"""

import contextlib
import importlib.util
import io
import tempfile
import unittest
from pathlib import Path
from types import ModuleType

HERE = Path(__file__).resolve().parent
LIBRARY = HERE.parent / "target" / "release" / "libricemath_beams_capi.a"
HEADER = HERE.parent / "capi" / "include" / "ricemath_beams.h"


def load_checker() -> ModuleType:
    """Load tools/check_c_exports.py as a module without changing sys.path."""
    spec = importlib.util.spec_from_file_location("check_c_exports", HERE / "check_c_exports.py")
    assert spec is not None
    assert spec.loader is not None
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


check = load_checker()


class HeaderReaderTests(unittest.TestCase):
    """Header reader cases that the gate step depends on."""

    def test_name_in_comment_is_not_declared(self) -> None:
        """A rm_ name inside a block comment or a line comment is not a declaration."""
        text = "/* rm_hidden(double) */\n// rm_gone(int x);\ndouble rm_shown(double x);\n"
        assert check.declared_names(text) == {"rm_shown"}

    def test_callback_parameter_is_not_declared(self) -> None:
        """A rm_ name used as a callback parameter is not a declaration."""
        text = "int32_t rm_apply(int32_t (*rm_callback)(double), double x);\n"
        assert check.declared_names(text) == {"rm_apply"}

    def test_declaration_on_three_lines_is_found(self) -> None:
        """A declaration split over three lines still gives its name."""
        text = "int32_t\nrm_wide(\n    double x,\n    double y);\n"
        assert check.declared_names(text) == {"rm_wide"}

    def test_macro_is_not_declared(self) -> None:
        """A function-like macro with an rm_ name is not a declaration."""
        text = (
            "#define rm_limit(x) ((x) + 1)\n"
            "#define rm_long(a) \\\n    ((a))\n"
            "int rm_real(int x);\n"
        )
        assert check.declared_names(text) == {"rm_real"}

    def test_typedef_and_static_inline_are_not_declared(self) -> None:
        """A typedef of a function pointer and a static inline function are skipped."""
        text = (
            "typedef int (*rm_fn)(int);\n"
            "static inline int rm_inline(int x) { return x; }\n"
            "int rm_real(int x);\n"
        )
        assert check.declared_names(text) == {"rm_real"}

    def test_function_pointer_field_is_not_declared(self) -> None:
        """A function pointer field inside a struct body is not a declaration."""
        text = "struct s { void (*rm_cb)(int); };\nint rm_real(int x);\n"
        assert check.declared_names(text) == {"rm_real"}

    def test_names_without_prefix_are_ignored(self) -> None:
        """A function whose name does not start with rm_ is not collected."""
        assert check.declared_names("double other(double x);\n") == set()


@unittest.skipUnless(LIBRARY.exists(), "the release library is built by the gate before this test")
class ExitCodeTests(unittest.TestCase):
    """The checker exits 1 when a declaration is missing from a copy of the header."""

    def test_removed_declaration_fails(self) -> None:
        """Removing one declaration from a copy of the header gives exit code 1."""
        lines = HEADER.read_text(encoding="utf-8").splitlines(keepends=True)
        target = next(line for line in lines if line.startswith("int32_t rm_beams_reactions("))
        with tempfile.TemporaryDirectory() as directory:
            copy = Path(directory) / "ricemath_beams.h"
            copy.write_text("".join(line for line in lines if line != target), encoding="utf-8")
            output = io.StringIO()
            with contextlib.redirect_stdout(output):
                code = check.main([str(LIBRARY), str(copy)])
        assert code == 1
        assert "exported, not in the header: rm_beams_reactions" in output.getvalue()

    def test_empty_header_fails(self) -> None:
        """A header with no rm_ declaration gives exit code 1."""
        with tempfile.TemporaryDirectory() as directory:
            empty = Path(directory) / "empty.h"
            empty.write_text("/* nothing here */\n", encoding="utf-8")
            with contextlib.redirect_stdout(io.StringIO()):
                code = check.main([str(LIBRARY), str(empty)])
        assert code == 1


if __name__ == "__main__":
    unittest.main()
