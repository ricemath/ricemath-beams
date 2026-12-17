# demand-1f44ff78 notes
Plan: make perl/ tests skip cleanly without C library or repo files; add NAME/VERSION_FROM to Makefile.PL; keep gate running library tests unskipped.
Check gate.sh exit and perl tests first.
- 08:50 tarball test: 22-pod.t skip only when configured; fixing to skip whenever library absent
