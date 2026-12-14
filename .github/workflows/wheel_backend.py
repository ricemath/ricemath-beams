"""Complete maturin's source archive and build its caller's C library at pip build time.

The archive contains this module as an in-tree PEP 517 backend. Wheel metadata
and extension compilation remain delegated to maturin. No binary is shipped in
or needed to build the source archive.
"""

import io
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tarfile
import tomllib


def build_wheel(wheel_directory, config_settings=None, metadata_directory=None):
    """Build the C layer before asking maturin to build and bundle the extension."""
    root = Path.cwd()
    project = tomllib.loads((root / "pyproject.toml").read_text())
    c_manifest = tomllib.loads((root / "capi/Cargo.toml").read_text())
    package = c_manifest["package"]["name"]
    stem = c_manifest.get("lib", {}).get("name", package.replace("-", "_"))
    target_dir = root / "target/source-capi"
    command = [
        "cargo", "build", "--release", "--locked", "-j", "2",
        "--manifest-path", str(root / "Cargo.toml"),
        "--target-dir", str(target_dir), "-p", package,
    ]
    # Respect an explicitly requested Cargo target for source builds as well.
    target = os.environ.get("CARGO_BUILD_TARGET")
    subprocess.run(command, check=True)
    output = target_dir / target / "release" if target else target_dir / "release"
    suffix = ".dll" if sys.platform == "win32" else ".dylib" if sys.platform == "darwin" else ".so"
    library = ("" if sys.platform == "win32" else "lib") + stem + suffix
    destination = root / project["tool"]["maturin"]["python-packages"][0] / "_lib"
    destination.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(output / library, destination / library)
    command = [
        "maturin", "build", "--release", "--locked", "--interpreter", sys.executable,
        "--out", wheel_directory,
    ]
    subprocess.run(command, check=True)
    wheels = list(Path(wheel_directory).glob("*.whl"))
    if len(wheels) != 1:
        raise ValueError("expected exactly one source-built wheel")
    return wheels[0].name


def get_requires_for_build_wheel(config_settings=None):
    """The pyproject build-system table already declares maturin."""
    return []


def complete_sdist(archive):
    """Add workspace member sources and this backend to a maturin source archive."""
    path = Path(archive)
    root = Path.cwd()
    with tarfile.open(path, "r:gz") as source:
        entries = [(member, source.extractfile(member).read())
                   for member in source.getmembers() if member.isfile()]
    prefix = entries[0][0].name.split("/", 1)[0]
    files = {member.name: data for member, data in entries}
    config_name = prefix + "/pyproject.toml"
    config = files[config_name].decode()
    config = config.replace('build-backend = "maturin"',
                            'build-backend = "wheel_backend"\nbackend-path = ["."]', 1)
    if 'build-backend = "wheel_backend"' not in config:
        raise ValueError("source archive must use the maturin backend")
    files[config_name] = config.encode()
    files[prefix + "/wheel_backend.py"] = Path(__file__).read_bytes()
    # Include workspace member sources, never target/ or a local binary.
    members = tomllib.loads((root / "Cargo.toml").read_text())["workspace"]["members"]
    for member in members:
        folder = root / member
        paths = [folder / "Cargo.toml"]
        for directory in ("src", "include", "tests", "examples"):
            paths.extend((folder / directory).rglob("*"))
        for optional in ("Cargo.lock", "build.rs"):
            if (folder / optional).is_file():
                paths.append(folder / optional)
        for source in paths:
            if source.is_file():
                files[prefix + "/" + source.relative_to(root).as_posix()] = source.read_bytes()
    for name in list(files):
        if "/_lib/" in name or name.endswith((".so", ".pyd", ".dll", ".dylib")):
            del files[name]
    temporary = path.with_suffix(".tmp")
    with tarfile.open(temporary, "w:gz") as result:
        for name, data in sorted(files.items()):
            member = tarfile.TarInfo(name)
            member.size = len(data)
            member.mode = 0o644
            result.addfile(member, io.BytesIO(data))
    temporary.replace(path)


if __name__ == "__main__":
    complete_sdist(sys.argv[1])
