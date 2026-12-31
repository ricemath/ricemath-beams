# Basics: the small rules of the repository, the parts list and the pkg-config file of the C library.
step "Basics: the small rules of the repository (files, versions, workflows, links, words, package)"
python3 -I tools/parts.py --write
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py

step "C library: parts list and pkg-config file"
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-beams-capi "$basics_tmp/capi.cdx.json"
test -s "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_beams_capi.so "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_beams_capi
PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --exists ricemath_beams_capi
cc -std=c99 -Wall -Wextra -Werror -pedantic capi/examples/example.c $(PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig" pkg-config --cflags --libs ricemath_beams_capi) -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > "$basics_tmp/example.out"
diff -u target/capi/example.expected "$basics_tmp/example.out"
