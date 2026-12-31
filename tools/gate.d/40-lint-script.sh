# Independent language lint checks; build-dependent checks remain in their language steps.
step "Language lint: all folders and isolated script tests"
sh tools/lint.sh --all
nice -n 10 cargo test --offline --locked -j 2 --test lint_script
