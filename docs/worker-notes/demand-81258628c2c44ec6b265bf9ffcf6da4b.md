I will inspect the four language APIs and their coverage tests for beam_check equivalents.
I will document existing names or implement missing bindings with language replay tests.
I will regenerate the language gap lists and affected generated documentation.
I will run focused language and generator checks; the factory will run the full gate.
The four folders have no beam_check alias. I will add the Go composition and C bindings, using plain_api.txt for replay.
The Go replay first failed because BeamCheck was absent, and now passes with matching f64 bits. R and Perl bindings are written; MATLAB generation now handles the mixed result record.
The gap checker passes with all four beam_check lines removed and f32 gaps retained. I added language documentation and replay tests; Go lint needs a small helper split, and Perl tools need the gate's PERL5LIB.
Perl replay passed all 13 checks, including missing ratio and invalid length. Go lint is clean; all Go tests and the R/Octave focused tests are running.
Go, Perl, R and Octave saved-bit replay tests pass. Perl lint found complexity in the shared adapter, so I isolated the new mixed-record call; I am adding all-case and validation checks before the final focused suites.
All-case Go checks pass. I am keeping the task's existing f32 gaps unchanged, correcting the Perl-only adapter and rerunning the language lists from their authorized base before the final checks.
Perl lint is now clean without exceptions. The coverage regression tests (11), page check, and PHP/keep/number-form/notebook generator checks pass. The complete affected language suites are running; the full gate remains for the factory.
All R tests pass (533 assertions). Full language runs found expected follow-up work: Perl's export count/POD coverage need the new function, one test import is missing, Go test formatting needs gofumpt, and Octave page examples need investigation.
I corrected the Perl export count and POD, imported reactions in its all-case test, and gave MATLAB the complete checked-example section its page tests require. The new R checks and all saved-bit replays remain green.
The Perl suite now passes all 2219 checks; R passes 533. The exact base comparison confirms each language lost only beam_check. Octave's function-list documentation output must include the new generated function, which I am updating.
The remaining Octave page mismatch was its displayed computing-function count. I regenerated that number from the generator's list; Go and R lint have passed, and the final Octave suite and Perl/MATLAB lint are finishing.
Finished: all Go tests, Perl (2219 checks), R (533 assertions), Octave (32 blocks), four-language lint, coverage/self-tests/exports, pages, parts, generator checks and diff whitespace checks passed. Each gap list lost exactly beam_check and no other function. The full gate was not run, as required by this session; the factory must run it.
