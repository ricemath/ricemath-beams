#!/bin/sh
# Lint of the languages other than Rust and Python: tools/lint.sh [--all | --list | LANGUAGE ...]
# With no argument it takes the languages whose folder has a change that no shared branch has. It builds nothing.
# A missing tool is an error. The gate runs it with --all.
set -u
cd "$(dirname "$0")/.." || exit 1
for place in "$HOME/.local/bin" "$HOME/.local/opt/gnatcheck/gate-bin" "$HOME/.local/rlang/bin" "$HOME/perl5/bin"; do
    PATH="$PATH:$place"
done
JS_TOOLS=${RICEMATH_JS_TOOLS:-$HOME/.local/share/ricemath-js-tools}
PATH="$JS_TOOLS/node_modules/.bin:$PATH"
export PATH LC_ALL=C.UTF-8
export PERL5LIB="$HOME/perl5/lib/perl5${PERL5LIB:+:$PERL5LIB}"
OUT=$(mktemp -d) || exit 1
trap 'rm -rf "$OUT"' EXIT
COBOL_FORM=-free
LANGUAGES="capi wasm go ada r java csharp fortran cobol perl matlab excel excel-xll php perl-alien kotlin swift vb"

# The files with a change: commits that only this branch and its own task branch have, and the working tree.
changed() {
    git log --format= --name-only HEAD --not --exclude='origin/task/*' --remotes=origin
    git diff --name-only HEAD
    git ls-files --others --exclude-standard
}

files() { # files FOLDER PATTERN...: tracked and new source files below the folder
    folder=$1; shift
    for pattern in "$@"; do git ls-files --cached --others --exclude-standard -- "$folder/$pattern"; done | sort -u
}

require_tools() {
    for tool in "$@"; do
        command -v "$tool" >/dev/null 2>&1 || { echo "lint: required tool $tool is not installed" >&2; return 1; }
    done
}

lint_capi() {
    require_tools gcc g++ clang-tidy cppcheck
    C_INC="-I capi/include"; C_HEADERS="capi/include/*.h"
    C_FILES=$(files capi '*.c')
    W="-Wall -Wextra -Wpedantic -Werror"
  for f in $C_FILES; do gcc -std=c99 $W -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $C_INC -c "$f" -o /dev/null; done
  for h in $C_HEADERS; do
    echo "#include \"$h\"" | gcc -std=c11 $W -fsyntax-only -I . -x c -
    echo "#include \"$h\"" | g++ -std=c++11 $W -fsyntax-only -I . -x c++ -
  done
  clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet $C_FILES -- -std=c99 $C_INC
  cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet $C_INC $C_FILES

}

type_check() { # each TypeScript project below the folder
    for p in $(files "$1" 'tsconfig*.json' '*/tsconfig*.json'); do tsc --noEmit -p "$p" || return 1; done
}

lint_wasm() {
    require_tools node
    for f in $(files wasm '*.js' '*.mjs'); do node --check "$f" || return 1; done
    for f in $(files tools '*.js' '*.mjs'); do node --check "$f" || return 1; done
    if [ -d wasm/js ]; then
        require_tools tsc
        tsc -p tools/lint/tsconfig.lint.json || return 1
    fi
    type_check wasm
}

lint_go() {
    require_tools gofmt go gofumpt goimports golangci-lint
    out=$(gofmt -l go)
    [ -z "$out" ] || { printf '%s\n' "$out"; return 1; }
    for tool in gofumpt goimports; do
        out=$("$tool" -l go)
        [ -z "$out" ] || { printf '%s\n' "$out"; return 1; }
    done
    (cd go && CGO_ENABLED=0 go vet ./... && CGO_ENABLED=0 golangci-lint run --config .golangci.yml ./...)
}

lint_ada() {
    require_tools gnatformat gnatcheck
    export RICEMATH_ADA_OBJ="$OUT/ada"
    export GPR_PROJECT_PATH="${GPR_PROJECT_PATH:+$GPR_PROJECT_PATH:}/usr/share/gpr"
    gnatformat --check -P ada/ricemath_beams.gpr
    gnatformat --check -P ada/tests/tests.gpr
    mkdir -p "$RICEMATH_ADA_OBJ/lib"
    gnatcheck -P ada/ricemath_beams.gpr -rules -from="$PWD/ada/gnatcheck.rules"
}

lint_r() {
    require_tools Rscript
    Rscript -e 'for (f in list.files("r", "[.]R$", recursive = TRUE, full.names = TRUE)) parse(f)' >/dev/null || return 1
    Rscript -e 'e <- new.env(); for (f in list.files("r/R", full.names = TRUE)) sys.source(f, e)
        x <- character(); codetools::checkUsageEnv(e, report = function(m) x <<- c(x, m), suppressLocalUnused = FALSE)
        x <- grep("no visible|C_", x, value = TRUE, invert = TRUE); cat(x, sep = ""); quit(status = length(x) > 0)'
}

lint_java() {
    require_tools javac javadoc
    javac -J-XX:ActiveProcessorCount=2 --release 22 -Xlint:all -Werror -d "$OUT/java-main" $(files java 'src/main/*.java')
    javac -J-XX:ActiveProcessorCount=2 --release 22 -Xlint:all -Werror -cp "$OUT/java-main" -d "$OUT/java" $(files java 'src/test/java/*.java')
    javadoc -J-XX:ActiveProcessorCount=2 --release 22 -Xdoclint:all -Werror -quiet -d "$OUT/java-doc" $(files java 'src/main/*.java')
}

lint_csharp() {
    require_tools dotnet
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace csharp --folder --verify-no-changes
}

lint_fortran() { # a file waits until the modules that it uses exist
    require_tools gfortran
    todo=$(files fortran 'src/*.f90')
    while [ -n "$todo" ]; do
        wait=
        diagnostics=
        for f in $todo; do
            output=$(gfortran -std=f2018 -ffree-line-length-none -Wall -Wextra -Werror -fsyntax-only -J "$OUT" -I "$OUT" -I fortran/src "$f" 2>&1) || {
                wait="$wait $f"
                diagnostics="$diagnostics$output"
            }
        done
        [ "$(echo $wait)" != "$(echo $todo)" ] || { printf '%s\n' "$diagnostics" >&2; return 1; }
        todo=$wait
    done
}

lint_cobol() {
    require_tools cobc
    books=$(files cobol '*.cpy' | sed 's|/[^/]*$||; s|^|-I |' | sort -u)
    for f in $(files cobol '*.cbl' '*.cob'); do
        cobc -fsyntax-only -Wall $COBOL_FORM $books "$f" || return 1
    done
}

lint_perl() {
    require_tools perl perlcritic perltidy podchecker diff
PERL_FILES=$(find perl -type f \( -name '*.pm' -o -name '*.t' -o -name '*.pl' -o -name Makefile.PL \) | sort)
for f in $PERL_FILES; do
  out=$(perl -Iperl/lib -c "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  printf '%s\n' "$out"
done
for f in $(find perl -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  printf '%s\n' "$out"
  if printf '%s\n' "$out" | grep -Eq '\*\*\* (ERROR|WARNING)'; then exit 1; fi
done

perl -ne '
  if (/\#\# \s* no \s+ critic\b/x) {
    /\#\# \s* no \s+ critic \s+ \( [A-Za-z]\w*(?:::\w+)*(?:\s+[A-Za-z]\w*(?:::\w+)*)* \) \s+ -- \s+ \S/x
      or die "$ARGV:$.: no critic requires a named policy and -- reason\n";
  }
' $(find perl -type f | sort)
perlcritic --profile perl/.perlcriticrc $PERL_FILES

perltidy -v | head -n 1
for f in $PERL_FILES; do
  perltidy --profile=perl/.perltidyrc -st "$f" > "$OUT/perltidy"
  diff -u "$f" "$OUT/perltidy"
done


}

lint_matlab() {
    require_tools mh_style mh_lint mh_metric mkoctfile gcc clang-tidy cppcheck
bad_exceptions=$(grep -rEn 'mh:ignore_style' matlab --include='*.m' | grep -Ev 'mh:ignore_style -- [^ ]' || true)
bad_exceptions=$bad_exceptions$(grep -rn 'pragma Justify' matlab --include='*.m' | grep -Ev 'pragma Justify\([a-z_]+, "[^"]+", "[^"]+"\)' || true)
if [ -n "$bad_exceptions" ]; then
  echo "A lint exception needs a reason:"; echo "$bad_exceptions"; exit 1
fi
for tool in mh_style mh_lint mh_metric; do
  if [ "$tool" = mh_metric ]; then "$tool" --ci matlab; else "$tool" matlab; fi
done
OCT_INC="$(mkoctfile -p OCTINCLUDEDIR)"
M_INC="-Icapi/include -Imatlab/src -Imatlab/generated -isystem $OCT_INC"
gcc -std=c99 -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow -Wstrict-prototypes -Wmissing-prototypes -Wcast-qual -Wcast-align -Wformat=2 -Wundef -Wnull-dereference -Wdouble-promotion -Wvla -fanalyzer $M_INC -c matlab/src/mex_core.c -o /dev/null
clang-tidy --config-file=tools/lint/clang-tidy.yaml --quiet matlab/src/mex_core.c -- -std=c99 $M_INC
cppcheck --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c99 --quiet -I capi/include -I matlab/src -I matlab/generated matlab/src/mex_core.c

}

lint_excel() {
    require_tools tsc eslint prettier python3
tsc -p excel/tsconfig.json --noEmit
tsc --strict --noEmit --target ES2022 --module NodeNext --erasableSyntaxOnly --rewriteRelativeImportExtensions --verbatimModuleSyntax --noUncheckedIndexedAccess --types node --typeRoots "$JS_TOOLS/node_modules/@types" excel/tests/*.test.ts

python3 -I - <<'PY_EXCEL'
from pathlib import Path
import re
import sys
valid = re.compile(r"\s*// eslint-disable-next-line [\w@/-]+(?:,\s*[\w@/-]+)* -- \S.*")
failed = False
for path in sorted(Path("excel").rglob("*")):
    if path.suffix not in {".ts", ".js", ".mjs"}:
        continue
    for line, text in enumerate(path.read_text().splitlines(), 1):
        if "eslint-disable" in text and not valid.fullmatch(text):
            print(f"{path}:{line}: eslint-disable requires a named rule and -- reason")
            failed = True
sys.exit(1 if failed else 0)
PY_EXCEL
eslint --config excel/eslint.config.mjs --max-warnings 0 excel/src excel/tests
prettier --config excel/package.json --check excel


}

lint_excel_xll() {
    require_tools x86_64-w64-mingw32-gcc clang-tidy cppcheck
    XLL_CC=x86_64-w64-mingw32-gcc
XLL_MINGW=$("$XLL_CC" -print-sysroot)
XLL_MINGW=${XLL_MINGW:-/usr/x86_64-w64-mingw32}
clang-tidy --config-file=excel-xll/.clang-tidy --quiet excel-xll/src/xll.c excel-xll/tests/harness.c -- --target=x86_64-w64-mingw32 -std=c11 -Icapi/include -Iexcel-xll/src -isystem "$XLL_MINGW/include"
cppcheck --platform=win64 --enable=warning,style,performance,portability --error-exitcode=1 --inline-suppr --std=c11 --quiet -D_WIN64 -Icapi/include -Iexcel-xll/src excel-xll/src/xll.c excel-xll/tests/harness.c

}

lint_php() {
    require_tools php
for f in php/src/*.php php/tests/*.php; do php -l "$f" >/dev/null; done
}

lint_perl_alien() {
    require_tools perl podchecker perlcritic perltidy diff
ALIEN_FILES=$(find perl-alien -type f \( -name '*.pm' -o -name '*.t' -o -name Makefile.PL \) | sort)
for f in $ALIEN_FILES; do
  out=$(perl -Iperl-alien/lib -c "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  printf '%s\n' "$out"
done
for f in $(find perl-alien -type f -name '*.pm' | sort); do
  out=$(podchecker -warnings -warnings "$f" 2>&1) || { printf '%s\n' "$out"; exit 1; }
  if printf '%s\n' "$out" | grep -Eq '\*\*\* (ERROR|WARNING)'; then printf '%s\n' "$out"; exit 1; fi
done
perl -ne '
  if (/\#\# \s* no \s+ critic\b/x) {
    /\#\# \s* no \s+ critic \s+ \( [A-Za-z]\w*(?:::\w+)*(?:\s+[A-Za-z]\w*(?:::\w+)*)* \) \s+ -- \s+ \S/x
      or die "$ARGV:$.: no critic requires a named policy and -- reason\n";
  }
' $(find perl-alien -type f | sort)
perlcritic --profile perl-alien/.perlcriticrc $ALIEN_FILES
for f in $ALIEN_FILES; do
  perltidy --profile=perl-alien/.perltidyrc -st "$f" > "$OUT/perltidy"
  diff -u "$f" "$OUT/perltidy"
done
}

lint_kotlin() {
    require_tools javac kotlinc
    javac -J-XX:ActiveProcessorCount=2 --release 22 -d "$OUT/kotlin-java" java/src/main/java/com/ricemath/beams/*.java
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java" -d "$OUT/kotlin" kotlin/src/main/kotlin/com/ricemath/beams/kotlin/*.kt
    kotlinc -Werror -jvm-target 22 -cp "$OUT/kotlin-java:$OUT/kotlin" -d "$OUT/kotlin-test" kotlin/src/test/kotlin/*.kt
}

lint_swift() {
    require_tools swiftc
    for f in $(files swift '*.swift'); do swiftc -frontend -parse "$f" || return 1; done
}

lint_vb() {
    require_tools dotnet
    DOTNET_CLI_TELEMETRY_OPTOUT=1 DOTNET_NOLOGO=1 dotnet format whitespace vb --folder --verify-no-changes
}

require_tools git cut sort grep tr cat touch || exit 1

case "${1-}" in
    --all | --list) selected=$LANGUAGES ;;
    "") selected=$(changed | cut -d/ -f1 | sort -u) ;;
    *) selected=$* ;;
esac
for language in $LANGUAGES; do
    [ -d "$language" ] && printf '%s\n' $selected | grep -qx "$language" || continue
    if [ "${1-}" = --list ]; then echo "$language"; continue; fi
    function=$(printf '%s' "$language" | tr - _)
    (set -e; "lint_$function") >"$OUT/$language.txt" 2>&1
    status=$?
    if [ "$status" -ne 0 ]; then
        cat "$OUT/$language.txt"
        echo "lint: $language has findings"
        touch "$OUT/red"
    fi
    echo "lint: $language is done"
done
test ! -e "$OUT/red"
