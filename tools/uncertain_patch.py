"""One-time edit of tools/gate.sh and c-release.yml for the uncertain header."""
p = "tools/gate.sh"
s = open(p).read()
a = 'step "C library: header is valid C++11"\n'
assert a in s
new = (
    'step "C library: uncertain header, C99 test and C++11 syntax"\n'
    "cc -std=c99 -D_POSIX_C_SOURCE=200809L -Wall -Wextra -Werror -pedantic -I capi/include -I capi/tests"
    " capi/tests/uncertain.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/capi/uncertain\n"
    "target/capi/uncertain\n"
    "printf '#include \"second_measured.h\"\\n#include \"ricemath_beams_uncertain.h\"\\n#include \"second_measured.h\"\\n'"
    " | c++ -std=c++11 -Wall -Wextra -Werror -fsyntax-only -I capi/include -I capi/tests -x c++ -\n\n"
)
if "uncertain header" not in s:
    s = s.replace(a, new + a)
    open(p, "w").write(s)
p = ".github/workflows/c-release.yml"
s = open(p).read()
s = s.replace(
    'cp capi/include/ricemath_beams.h "stage/$package/include/"',
    'cp capi/include/ricemath_beams.h capi/include/ricemath_beams_uncertain.h "stage/$package/include/"',
)
open(p, "w").write(s)
