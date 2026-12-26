Plan: edit .github/workflows/platform-tests.yml (Alpine set +f before star lines; binfmt install + version check steps), add a Rust test in tests/ that runs the Alpine find-package sh snippet on 0/1/2 .crate files and checks step order, then run that test.
- edited platform-tests.yml emulated (binfmt install + version check); added tests/platform_tests_workflow.rs; running it
- tests pass (5/5), node platform-tests.test.mjs run; committing
- fixed node regression (duplicate target name); committed; final
