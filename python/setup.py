# Copyright (c) 2026 Kevin J. Rice
"""Build the C library of capi/ with cargo and put it inside a platform wheel of pyrmbeams."""

import os
import shutil
import sys
from pathlib import Path

from setuptools import Distribution, setup
from setuptools.command.bdist_wheel import bdist_wheel
from setuptools.command.build_py import build_py

HERE = Path(__file__).resolve().parent
ROOT = HERE.parent
BUILD = ROOT / "target" / "python-build"
LIBRARY = {"darwin": "libricemath_beams_capi.dylib", "win32": "ricemath_beams_capi.dll"}.get(
    sys.platform,
    "libricemath_beams_capi.so",
)


class BuildWithLibrary(build_py):
    """Run cargo for the C library and copy it into the build copy of pyrmbeams/_lib/."""

    def run(self) -> None:
        """Build the Python files, then add the release C library."""
        super().run()
        cargo = shutil.which("cargo")
        if cargo is None:
            message = "cargo is required to build the pyrmbeams wheel"
            raise RuntimeError(message)
        manifest = str(ROOT / "Cargo.toml")
        self.spawn(
            [cargo, "build", "--release", "--locked", "--manifest-path", manifest]
            + ["-p", "ricemath-beams-capi"],
        )
        triple = os.environ.get("CARGO_BUILD_TARGET")
        release = ROOT / "target" / triple / "release" if triple else ROOT / "target" / "release"
        source = release / LIBRARY
        if not source.is_file():
            message = f"cargo did not make {source}"
            raise RuntimeError(message)
        destination = Path(self.build_lib) / "pyrmbeams" / "_lib"
        destination.mkdir(parents=True, exist_ok=True)
        shutil.copy2(source, destination / LIBRARY)


class PlatformDistribution(Distribution):
    """A distribution with a native part, so the wheel has a platform tag and never `-any`."""

    def has_ext_modules(self) -> bool:
        """Report the bundled C library as a native part."""
        return True


def wheel_command() -> type:
    """Return bdist_wheel with the tag `py3-none-<platform>`: ctypes needs no Python ABI."""
    from setuptools.command.bdist_wheel import bdist_wheel  # noqa: PLC0415

    class PlatformWheel(bdist_wheel):
        """Wheel for any Python 3 on one platform."""

        def get_tag(self) -> tuple[str, str, str]:
            """Keep the platform part and drop the Python ABI part."""
            return ("py3", "none", super().get_tag()[2])

    return PlatformWheel


BUILD.mkdir(parents=True, exist_ok=True)
setup(
    distclass=PlatformDistribution,
    cmdclass={"build_py": BuildWithLibrary, "bdist_wheel": wheel_command()},
    options={
        "build": {"build_base": str(BUILD / "build")},
        "egg_info": {"egg_base": str(BUILD)},
    },
)
