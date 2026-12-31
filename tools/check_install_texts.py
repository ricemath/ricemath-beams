"""Check that user pages never say a package is absent from a registry (standard library only).

A package on NuGet, Maven Central, npm, CPAN, PyPI or crates.io keeps its page for
ever, so a page that says "not on NuGet yet" would stay untrue after the release.
This check fails on such a sentence in any user page and names the page.
Run `python3 -I tools/check_install_texts.py --self-test` for the self-test;
run it with no argument to check the pages of the repository.
"""

import re
import sys
from pathlib import Path

ABSENT = re.compile(
    r"\bnot\s+(?:yet\s+)?(?:on|in)\s+(?:NuGet|Maven\s+Central|npm|CPAN|PyPI|crates\.io)\b",
    re.IGNORECASE,
)
SKIP_PARTS = {"worker-notes", "target", ".git", "vendor", "node_modules"}


def user_pages(root: Path) -> list[Path]:
    """Return the user pages: the root README, the language READMEs and the docs folder."""
    seen: set[Path] = set()
    pages: list[Path] = []
    candidates = (
        *root.glob("README.md"),
        *root.glob("*/README.md"),
        *root.glob("docs/**/*.md"),
    )
    for path in candidates:
        rel = path.relative_to(root)
        if SKIP_PARTS & set(rel.parts) or path in seen:
            continue
        seen.add(path)
        pages.append(path)
    return pages


def findings(name: str, text: str) -> list[str]:
    """Return one line per sentence of the page that says a package is absent from a registry."""
    return [
        f"{name}:{number}: says a package is absent from a registry: {line.strip()}"
        for number, line in enumerate(text.splitlines(), start=1)
        if ABSENT.search(line)
    ]


def self_test() -> int:
    """Check the pattern on sample sentences; return 0 when every expectation holds."""
    bad = "The package is not on NuGet yet. Until then, build it from the source."
    assert findings("sample.md", bad), "the sentence with NuGet must fail"
    assert findings("sample.md", "Not in PyPI.")
    assert findings("sample.md", "The package is not yet on Maven Central.")
    assert findings("sample.md", "It is not in crates.io today.")
    fallback = "If the registry does not have this version, build it from the source."
    assert not findings("sample.md", fallback)
    assert not findings("sample.md", "dotnet add package RiceMath.Beams --version 0.2.0")
    named = findings("csharp/README.md", bad)
    assert named, "the finding must exist"
    assert named[0].startswith("csharp/README.md:1:"), "the finding must name the page"
    print("check_install_texts: self-test OK")
    return 0


def main() -> int:
    """Run the self-test with --self-test, otherwise check the repository pages."""
    if "--self-test" in sys.argv[1:]:
        return self_test()
    root = Path(__file__).resolve().parent.parent
    problems: list[str] = []
    for path in user_pages(root):
        problems += findings(str(path.relative_to(root)), path.read_text(encoding="utf-8"))
    for line in problems:
        print(line)
    if problems:
        print(f"check_install_texts: {len(problems)} page sentence(s) say a package is absent")
        return 1
    print("check_install_texts: OK")
    return 0


if __name__ == "__main__":
    sys.exit(main())
