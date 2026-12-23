"""Run the guide's programs and compare their printed output (standard library only).

Use --write to refresh the displayed output from the programs. Run after the gate's
language builds so the same libraries and packages are used as the binding tests.
"""

import difflib
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "target/uncertainty-guide"
PAGE = ROOT / "docs/guide/numbers-with-an-uncertainty.md"
BLOCK = re.compile(r"<!-- run: ([\w-]+) -->\n```(\w+)\n([\s\S]*?)\n```\n\n```text\n([\s\S]*?)\n```")


def run(args: list[str | Path], *, cwd: Path = ROOT, env: dict | None = None) -> str:
    """Fail promptly on a build, runtime error or hung example."""
    result = subprocess.run(
        ["/usr/bin/nice", "-n", "10", *[str(a) for a in args]],
        cwd=cwd,
        env=env,
        text=True,
        capture_output=True,
        timeout=45,
        check=False,
    )
    if result.returncode:
        message = f"{args[0]} exited {result.returncode}\n{result.stdout}{result.stderr}"
        raise RuntimeError(message)
    return result.stdout


def execute(name: str, language: str, source: str) -> str:
    """Compile or interpret exactly the source displayed on the page."""
    suffix = {
        "rust": "rs",
        "c": "c",
        "go": "go",
        "js": "mjs",
        "python": "py",
        "r": "R",
        "perl": "pl",
        "matlab": "m",
        "java": "java",
        "ada": "adb",
        "fortran": "f90",
        "cobol": "cob",
    }[language]
    stem = "GuideExample" if language == "java" else "guide_example" if language == "ada" else name
    path = OUT / f"{stem}.{suffix}"
    path.write_text(source + "\n")
    binary = OUT / name
    env = dict(os.environ)
    env["LC_ALL"] = "C"
    env["LD_LIBRARY_PATH"] = str(ROOT / "target/release")
    env["RICEMATH_BEAMS_LIB"] = str(ROOT / "target/release/libricemath_beams_capi.so")
    if language == "go":
        return run(["go", "run", "-p", "2", path], cwd=ROOT / "go", env=env)
    if language == "js":
        return run(["node", path], env=env)
    if language == "python":
        env["PYTHONPATH"] = str(ROOT / "python")
        env["PYTHONDONTWRITEBYTECODE"] = "1"
        return run(["python3", path], env=env)
    if language == "r":
        return run(["Rscript", path], env=env)
    if language == "perl":
        return run(["perl", "-I", ROOT / "perl/lib", path], env=env)
    if language == "matlab":
        return run(
            [
                "octave",
                "--no-gui",
                "--no-window-system",
                "--norc",
                "--quiet",
                "--eval",
                f"addpath('matlab/src', 'matlab/generated', 'target/matlab'); run('{path}');",
            ],
            env=env,
        )
    return compiled(language, path, binary, env)


def compiled(language: str, path: Path, binary: Path, env: dict) -> str:
    """Build and run one compiled guide program."""
    if language == "rust":
        dependencies = [ROOT / "target/release/deps"]
        dependencies.extend(p.parent for p in (ROOT / "target/release/build").glob("**/out/*.rlib"))
        search = [arg for p in sorted(set(dependencies)) for arg in ["-L", f"dependency={p}"]]
        run(
            [
                "rustc",
                "--edition=2021",
                path,
                "--extern",
                f"ricemath_beams={ROOT}/target/release/libricemath_beams.rlib",
                *search,
                "-o",
                binary,
            ]
        )
    elif language == "c":
        run(
            [
                "cc",
                "-std=c99",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-pedantic",
                "-I",
                ROOT / "capi/include",
                path,
                ROOT / "target/release/libricemath_beams_capi.a",
                "-ldl",
                "-lpthread",
                "-lm",
                "-o",
                binary,
            ]
        )
    elif language == "java":
        run(
            [
                "javac",
                "-J-XX:ActiveProcessorCount=2",
                "--release",
                "22",
                "-Xlint:all",
                "-Werror",
                "-cp",
                ROOT / "target/java-main",
                "-d",
                OUT,
                path,
            ]
        )
        return run(
            [
                "java",
                "-XX:ActiveProcessorCount=2",
                "--enable-native-access=ALL-UNNAMED",
                f"-Dricemath.beams.lib={env['RICEMATH_BEAMS_LIB']}",
                "-cp",
                f"{ROOT}/target/java-main:{OUT}",
                "GuideExample",
            ],
            env=env,
        )
    elif language == "ada":
        run(
            [
                "gnatmake",
                "-q",
                "-gnat2022",
                "-j2",
                "-D",
                OUT,
                "-I" + str(ROOT / "ada/src"),
                path,
                "-o",
                binary,
                "-largs",
                "-L" + str(ROOT / "target/release"),
                "-lricemath_beams_capi",
            ],
            env=env,
        )
    elif language == "fortran":
        run(
            [
                "gfortran",
                "-std=f2018",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-I",
                ROOT / "fortran/src",
                "-J",
                OUT,
                ROOT / "fortran/src/ricemath_beams.f90",
                path,
                "-L",
                ROOT / "target/release",
                "-lricemath_beams_capi",
                "-o",
                binary,
            ],
            cwd=OUT,
            env=env,
        )
    elif language == "cobol":
        run(
            [
                "cobc",
                "-x",
                "-free",
                "-Wall",
                "-Wextra",
                "-Werror",
                "-I",
                ROOT / "cobol/copy",
                path,
                "-L",
                ROOT / "target/release",
                "-lricemath_beams_capi",
                "-o",
                binary,
            ],
            env=env,
        )
    return run([binary], env=env)


def main() -> None:
    """All new guide fences are executable programs or checked text output."""
    if sys.argv[1:] not in ([], ["--write"]):
        message = "usage: run_uncertainty_docs.py [--write]"
        raise SystemExit(message)
    text = PAGE.read_text()
    blocks = list(BLOCK.finditer(text))
    assert len(blocks) == len(re.findall(r"^```(?!text)\w+", text, re.MULTILINE)), (
        "unchecked guide fence"
    )
    OUT.mkdir(parents=True, exist_ok=True)
    for block in blocks:
        name, language, source, expected = block.groups()
        actual = execute(name, language, source).rstrip("\n")
        if sys.argv[1:] == ["--write"]:
            old = block.group(0)
            new = (
                old[: block.start(4) - block.start()] + actual + old[block.end(4) - block.start() :]
            )
            text = text.replace(old, new, 1)
            PAGE.write_text(text)
        elif actual != expected:
            difference = "\n".join(difflib.unified_diff(expected.splitlines(), actual.splitlines()))
            message = f"{name}: guide output differs\n{difference}"
            raise AssertionError(message)
        print(f"uncertainty guide: {name} output agrees")
    print(f"uncertainty guide: {len(blocks)} programs passed")


if __name__ == "__main__":
    main()
