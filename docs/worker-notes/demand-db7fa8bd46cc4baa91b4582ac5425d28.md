I will inspect the retained Perl loader implementation and reproduce the reported gate failure.
I will keep changes within the Perl task scope and preserve the existing acceptance criteria.
I will run focused Perl tests, then the declared project gate, and record concrete results.
The retained loader already filters Alien names and its seven focused tests pass; the full gate is running to reproduce the retained failure.
Focused lint exposed eight violations in the retained Alien test and a Makefile.PL formatting mismatch; corrected those without changing loader behavior.
The direct Perl gate section passes syntax, POD, and lint; perltidy found one more retained formatting mismatch in FFI.pm, now corrected. Alien::RiceMath is absent here, so standalone tests exercise the required missing-Alien environment.
Perl syntax, POD, and lint now pass for every distribution source. Corrected the guide dependency list to include Alien::RiceMath; the full gate has passed core Rust tests and is proceeding through platform checks.
All retained Alien test cases pass after lint fixes. The direct Perl gate section has reached fixture replay generation; the full gate continues through SIMD tests without failures so far.
