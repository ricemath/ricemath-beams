# COBOL binding notes

Will add `cobol/` over the C library (`capi/include/ricemath_beams.h`): copybooks for structs, status codes and constants; CALL each C function (COMP-2/COMP-1, integers by C width, scalars BY VALUE); PROCEDURE-POINTER for callbacks; name functions that cannot be called that way. Tests replay fixtures or C results, including a rejected input that returns a status without stopping. Gate step requires cobc (GnuCOBOL 3+), no skip. User page `cobol/README.md` matches the other language pages and is registered in `tools/check_pages.py`.

cobc 3.2.0 is installed. Next: read the header, a sibling binding, gate.sh and the user-page checker.
Probe: COMP-1 BY VALUE is float, COMP-2 is double, BINARY-LONG is int32, BINARY-C-LONG is size_t, NULL BY VALUE works. Struct sizes taken from the header. Next: copybooks, fixture replay, C-result test, user page, gate step.
- 2026-12-17T20:37:48Z launcher: no commit for 60 s; 90 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
- 2026-12-17T20:38:49Z launcher: no commit for 60 s; 151 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
- 2026-12-17T20:39:50Z launcher: no commit for 60 s; 212 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
- 2026-12-17T20:40:50Z launcher: no commit for 60 s; 272 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
- 2026-12-17T20:41:51Z launcher: no commit for 60 s; 333 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
- 2026-12-17T20:42:53Z launcher: no commit for 60 s; 395 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
- 2026-12-17T20:43:54Z launcher: no commit for 60 s; 455 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
- 2026-12-17T20:44:54Z launcher: no commit for 60 s; 516 s elapsed. Files changed so far: docs/worker-notes/demand-fe8e82b4612a46509febbad7b66cc287.md.
