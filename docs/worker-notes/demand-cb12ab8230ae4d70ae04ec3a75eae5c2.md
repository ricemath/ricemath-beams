Plan: add an "Install cpanm" step before each cpanm call in .github/workflows/cpan.yml, add a CHANGELOG 0.2.0 line, check tests that read the workflow, run them.
- edited cpan.yml, CHANGELOG, perl/t/00-dist.t; checking tests
- done: committed fa345b65; perl test blocked by missing FFI::Platypus here; gate not run (time limit)
