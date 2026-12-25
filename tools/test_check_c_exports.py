"""Unit tests for the header reader of tools/check_c_exports.py (standard library only).

Run: python3 -I tools/test_check_c_exports.py
"""

import importlib
import os
import subprocess
import sys
import tempfile
import unittest

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)

checker = importlib.import_module("check_c_exports")

REPO = os.path.dirname(HERE)


class HeaderReaderTest(unittest.TestCase):
    def names(self, text):
        return checker.declared_names(text)

    def test_name_in_comment_is_not_a_declaration(self):
        text = "/* int rm_hidden(void); */\n// rm_also_hidden(int x);\nint rm_shown(int x);\n"
        self.assertEqual(self.names(text), {"rm_shown"})

    def test_callback_parameter_is_not_a_declaration(self):
        text = "int rm_run(int (*rm_cb)(int), int n);\n"
        self.assertEqual(self.names(text), {"rm_run"})

    def test_declaration_on_three_lines(self):
        text = "double\nrm_long_name(\n    double a,\n    double b);\n"
        self.assertEqual(self.names(text), {"rm_long_name"})

    def test_macro_is_not_a_declaration(self):
        text = "#define rm_macro(x) ((x) + 1)\n#define rm_other \\\n    rm_macro(2)\nint rm_real(int x);\n"
        self.assertEqual(self.names(text), {"rm_real"})

    def test_typedef_and_struct_field_are_not_declarations(self):
        text = (
            "typedef int (*rm_fn_t)(int);\n"
            "typedef struct { int (*rm_field)(int); } rm_s;\n"
            "struct rm_holder { void (*rm_ptr)(void); };\n"
            "int rm_kept(void);\n"
        )
        self.assertEqual(self.names(text), {"rm_kept"})

    def test_static_inline_is_not_a_declaration(self):
        text = "static inline int rm_inline(int x) { return x; }\nint rm_plain(int x);\n"
        self.assertEqual(self.names(text), {"rm_plain"})

    def test_extern_c_block_is_read(self):
        text = '#ifdef __cplusplus\nextern "C" {\n#endif\nint rm_inside(void);\n#ifdef __cplusplus\n}\n#endif\n'
        self.assertEqual(self.names(text), {"rm_inside"})

    def test_removed_declaration_makes_check_exit_1(self):
        header = os.path.join(REPO, "capi", "include", "ricemath_beams.h")
        library = os.path.join(REPO, "target", "release", "libricemath_beams_capi.a")
        if not os.path.exists(library):
            self.skipTest("release library not built")
        with open(header, encoding="utf-8") as handle:
            lines = handle.readlines()
        target = None
        for line in lines:
            stripped = line.strip()
            if stripped.startswith("int32_t rm_beams_at(") and stripped.endswith(");"):
                target = line
                break
        self.assertIsNotNone(target, "expected declaration of rm_beams_at not found")
        with tempfile.TemporaryDirectory() as directory:
            copy = os.path.join(directory, "ricemath_beams.h")
            with open(copy, "w", encoding="utf-8") as handle:
                handle.writelines(line for line in lines if line != target)
            result = subprocess.run(
                [sys.executable, "-I", os.path.join(HERE, "check_c_exports.py"), library, copy],
                capture_output=True,
                text=True,
                check=False,
            )
        self.assertEqual(result.returncode, 1, result.stdout + result.stderr)
        self.assertIn("exported, not in the header: rm_beams_at", result.stdout)


if __name__ == "__main__":
    unittest.main()
