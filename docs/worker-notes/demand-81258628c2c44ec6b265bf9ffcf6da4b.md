I will inspect the four language APIs and their coverage tests for beam_check equivalents.
I will document existing names or implement missing bindings with language replay tests.
I will regenerate the language gap lists and affected generated documentation.
I will run focused language and generator checks; the factory will run the full gate.
The four folders have no beam_check alias. I will add the Go composition and C bindings, using plain_api.txt for replay.
The Go replay first failed because BeamCheck was absent, and now passes with matching f64 bits. R and Perl bindings are written; MATLAB generation now handles the mixed result record.
