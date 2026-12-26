"""Check that the Ada page says which packages need the C library.

Usage: python3 -I tools/check_ada_c_claims.py [--selftest]

A package needs the C library when a file in ada/src/ imports a C function (a function or a
variable with Import and a C convention). When there is one, docs/ada.md must name the C library
and each such package, must give the link line with -lricemath_beams_capi, and no listed page may
say that the library needs no C library. When there is none, the pages may say that no C library
is needed. Standard library only.
"""

import re
import sys
from pathlib import Path

ADA_SRC = "ada/src"
ADA_PAGE = "docs/ada.md"
PAGES = ["docs/ada.md", "ada/README.md", "README.md", "docs/pages/functions.md"]
LINK = "-lricemath_beams_capi"
FALSE_CLAIM = re.compile(r"library needs no C", re.IGNORECASE)
PACKAGE = re.compile(r"^\s*(?:private\s+)?package\s+([\w.]+)\s+is\b", re.MULTILINE)
IMPORT = re.compile(r"\bImport\b|External_Name")


def c_packages(sources: dict) -> list:
    """Return the packages (sorted) whose source file imports a C function."""
    names = []
    for text in sources.values():
        if IMPORT.search(text):
            match = PACKAGE.search(text)
            if match:
                names.append(match.group(1))
    return sorted(set(names))


def page_errors(page: str, text: str, packages: list) -> list:
    """Return the errors of one page, given the packages that need the C library."""
    errors = []
    if FALSE_CLAIM.search(text):
        errors.append("says that the library needs no C library")
    if packages and page == ADA_PAGE:
        if "C library" not in text:
            errors.append("does not name the C library")
        errors.extend("does not name the package " + name for name in packages if name not in text)
        if LINK not in text:
            errors.append("gives no link line with " + LINK)
    return errors


def run(root: Path) -> int:
    """Check every page; return 1 when a page is wrong, 0 otherwise."""
    sources = {p.name: p.read_text(encoding="utf-8") for p in (root / ADA_SRC).glob("*.ads")}
    packages = c_packages(sources)
    failed = False
    for page in PAGES:
        path = root / page
        if not path.exists():
            continue
        for error in page_errors(page, path.read_text(encoding="utf-8"), packages):
            print(page + ": " + error)
            failed = True
    if failed:
        return 1
    if packages:
        print("Ada C library: " + ", ".join(packages) + " named with the link line")
    else:
        print("Ada C library: no C import in ada/src, no C library needed")
    return 0


def selftest() -> int:
    """Check the checker on a true page and on false pages; return 0 when all agree."""
    packages = ["Ricemath_Beams.Uncertain_C"]
    good = (
        "The Ricemath_Beams.Uncertain_C package needs the C library. Link with "
        "-lricemath_beams_capi.\n"
    )
    false_page = "The library needs no C or Rust library at run time.\n"
    if page_errors(ADA_PAGE, good, packages):
        print("selftest: a true page failed")
        return 1
    if not page_errors(ADA_PAGE, false_page, packages):
        print("selftest: a false page passed")
        return 1
    if not page_errors(ADA_PAGE, good.replace("-lricemath_beams_capi", ""), packages):
        print("selftest: a page without a link line passed")
        return 1
    if page_errors("README.md", "No C library is needed.\n", []):
        print("selftest: a page with no C import failed")
        return 1
    print("selftest: ok")
    return 0


if __name__ == "__main__":
    if "--selftest" in sys.argv:
        sys.exit(selftest())
    sys.exit(run(Path()))
