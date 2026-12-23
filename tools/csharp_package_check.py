"""Gate check of the NuGet package: metadata, readme, library file and version (standard library only).

Usage: csharp_package_check.py <cargo-version> <rid> <library-file>
"""

import sys
import xml.etree.ElementTree as ET
import zipfile

version, rid, libfile = sys.argv[1:4]
with zipfile.ZipFile(f"target/nuget/RiceMath.Beams.{version}.nupkg") as z:
    names = z.namelist()
    nuspec = next(n for n in names if n.endswith(".nuspec"))
    root = ET.fromstring(z.read(nuspec))
ns = {"n": root.tag.split("}")[0].strip("{")}
meta = root.find("n:metadata", ns)


def field(name):
    return meta.findtext("n:" + name, namespaces=ns)


assert field("id") == "RiceMath.Beams"
assert field("version") == version, "package version differs from Cargo.toml"
assert field("license") == "MIT OR Apache-2.0"
assert field("readme") == "README.md" and "README.md" in names
assert field("projectUrl") == "https://ricemath.com"
assert meta.find("n:repository", ns).get("url") == "https://github.com/ricemath/ricemath-beams"
assert meta.find("n:dependencies/n:group/n:dependency", ns) is None, "package has a dependency"
assert f"runtimes/{rid}/native/{libfile}" in names
print("NuGet package: metadata, readme, library and version " + version + " agree with Cargo.toml")
