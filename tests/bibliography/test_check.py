"""Each failure of tools/bibliography.py --check, proved on a small sample tree.

Run: python3 -I tests/bibliography/test_check.py   (standard library only, well under 1 second)
"""

import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

TOOL = Path(__file__).resolve().parents[2] / "tools" / "bibliography.py"
SRC = "/// Doc.\npub fn foo() {}\n\n/// Doc.\npub fn bar() {}\n"
WORKS = '[w1]\nkind = "paper"\nauthors = ["A"]\ntitle = "T"\nyear = 1900\nchecked = "no"\n'
METHOD = (
    "# M\n\n## foo\n\n### Definition\n\nIt returns nothing.\n\n## "
    "bar\n\n### Definition\n\nIt returns nothing.\n"
)
FUNCS = (
    '[foo]\nkind = "definition"\nmethod = '
    '"docs/methods/a.md#foo"\n\n[bar]\nkind = "definition"\nmethod = '
    '"docs/methods/a.md#bar"\n'
)


def run(files: dict[str, str]) -> tuple[int, str]:
    """Make the sample tree, write the generated files, apply `files` on top, then check."""
    with tempfile.TemporaryDirectory() as d:
        root = Path(d)
        base = {
            "src/a.rs": SRC,
            "docs/bibliography/works.toml": WORKS,
            "docs/bibliography/functions.toml": FUNCS,
            "docs/methods/a.md": METHOD,
            "docs/missing-citations.txt": "",
            "docs/bibliography/first-gaps.txt": "",
        }
        base.update(files)
        for rel, text in base.items():
            p = root / rel
            p.parent.mkdir(parents=True, exist_ok=True)
            p.write_text(text)
        subprocess.run(
            args=[
                "/usr/bin/env",
                sys.executable,
                "-I",
                str(TOOL),
                "--root",
                d,
                "--scope",
                "src/a.rs",
                "--write",
            ],
            check=True,
        )
        # Keep the written files, but apply the overrides again where they were generated.
        for rel, text in files.items():
            (root / rel).write_text(text)
        r = subprocess.run(
            args=[
                "/usr/bin/env",
                sys.executable,
                "-I",
                str(TOOL),
                "--root",
                d,
                "--scope",
                "src/a.rs",
                "--check",
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        return r.returncode, r.stdout


__all__ = ["Check"]


class Check(unittest.TestCase):
    """Check bibliography success and each diagnostic on isolated sample trees."""

    def test_sample_is_green(self) -> None:
        """Sample is green."""
        code, out = run({})
        assert code == 0, out

    def test_function_without_entry_fails_and_names_it(self) -> None:
        """Function without entry fails and names it."""
        code, out = run({"docs/bibliography/functions.toml": FUNCS.split("[bar]", maxsplit=1)[0]})
        assert code == 1
        assert "bar: no entry" in out

    def test_complete_function_in_gap_list_fails(self) -> None:
        """Complete function in gap list fails."""
        code, out = run(
            {
                "docs/missing-citations.txt": "foo\twhy\n",
                "docs/bibliography/first-gaps.txt": "foo\n",
            }
        )
        assert code == 1
        assert "foo: is complete" in out

    def test_gap_name_not_in_first_gaps_fails(self) -> None:
        """Gap name not in first gaps fails."""
        funcs = FUNCS.split("[bar]", maxsplit=1)[0]
        code, out = run(
            {"docs/bibliography/functions.toml": funcs, "docs/missing-citations.txt": "bar\twhy\n"}
        )
        assert code == 1
        assert "bar: not in docs/bibliography/first-gaps.txt" in out

    def test_name_not_in_src_fails(self) -> None:
        """Name not in src fails."""
        code, out = run(
            {
                "docs/bibliography/functions.toml": FUNCS
                + '\n[ghost]\nkind = "definition"\nmethod = "docs/methods/a.md#foo"\n'
            }
        )
        assert code == 1
        assert "ghost: the entry names no public function" in out

    def test_ref_names_no_work_fails(self) -> None:
        """Ref names no work fails."""
        f = FUNCS.replace(
            'kind = "definition"\nmethod = "docs/methods/a.md#foo"',
            (
                'kind = "textbook"\nmethod = "docs/methods/a.md#foo"\nrefs = [{ '
                'work = "nope", locator = "p 1", read = "direct", role = '
                '"formula" }]'
            ),
        )
        code, out = run({"docs/bibliography/functions.toml": f})
        assert code == 1
        assert "work 'nope'" in out

    def test_via_missing_fails(self) -> None:
        """Via missing fails."""
        f = FUNCS.replace(
            'kind = "definition"\nmethod = "docs/methods/a.md#foo"',
            (
                'kind = "textbook"\nmethod = "docs/methods/a.md#foo"\nrefs = [{ '
                'work = "w1", locator = "p 1", read = "via", role = "formula" }]'
            ),
        )
        code, out = run({"docs/bibliography/functions.toml": f})
        assert code == 1
        assert "write via" in out

    def test_heading_missing_fails(self) -> None:
        """Heading missing fails."""
        code, out = run({"docs/methods/a.md": "# M\n\n## foo\n\n### Definition\n\nx\n"})
        assert code == 1
        assert "heading bar is missing" in out

    def test_direct_ref_without_locator_fails(self) -> None:
        """Direct ref without locator fails."""
        f = FUNCS.replace(
            'kind = "definition"\nmethod = "docs/methods/a.md#foo"',
            (
                'kind = "textbook"\nmethod = "docs/methods/a.md#foo"\nrefs = [{ '
                'work = "w1", locator = "missing", read = "direct", role = '
                '"formula" }]'
            ),
        )
        code, out = run({"docs/bibliography/functions.toml": f})
        assert code == 1
        assert "needs a locator" in out

    def test_written_file_that_differs_fails(self) -> None:
        """Written file that differs fails."""
        code, out = run({"src/a.rs": SRC + "// edited by hand\n"})
        assert code == 1
        assert "differs from what --write gives" in out

    def test_files_not_in_git_are_written_and_not_compared(self) -> None:
        """Files not in git are written and not compared."""
        code, out = run(
            {"docs/bibliography/works.bib": "edited\n", "docs/pages/bibliography.md": "edited\n"}
        )
        assert (code, "differs" in out) == (0, False), out

    def test_spec_read_more_than_register_fails(self) -> None:
        """Spec read more than register fails."""
        spec = "citations:\n  - source: x\n    work: w1\n    locator: p 1\n    read: direct\n"
        code, out = run({"spec/s.yaml": spec})
        assert code == 1
        assert "more than the register says" in out


if __name__ == "__main__":
    unittest.main()
