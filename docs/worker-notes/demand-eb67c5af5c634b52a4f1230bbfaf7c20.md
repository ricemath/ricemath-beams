Will inspect the five language folders and their coverage tests against the ten named gaps.
Will preserve existing APIs, document existing alternate names or technical exclusions, and implement only missing functions.
Will regenerate language gap lists and affected generated files, then run focused language and page checks.
The full gate is reserved for factory validation by the session instructions.
Inspected native Ada scope, worksheet numeric result conventions, COBOL books, and Fortran C bindings; next add concrete coverage tests and missing bindings.
Added failing gap regression, Ada technical exclusions, COBOL metadata paragraphs, Fortran whole-check binding, and Office.js functions. Next add XLL functions and language replay tests.
Implementations written; adding replay of existing plain_api data and metadata edge cases. Native C library build started successfully.
Gap inventory now closes all ten names; first TypeScript check caught a support-union type, now fixed. Running focused language builds and page checks.
Fortran full language tests passed, including nine whole-check baseline rows. COBOL replay passed 1394 rows. mw-test selected no Node tests, so using the gate-native Node command. XLL needs the native libraries reported by cargo rustc; correcting the focused link invocation.
Office.js: all 28 tests passed in under one second; TypeScript, page, basics and generator checks pass. Formatter command is absent and system ESLint lacks js-yaml; locating the installed tooling without adding dependencies.
XLL harness passed: 27 registered UDFs, 395 replay rows, nine whole-check baseline rows, metadata and invalid inputs, zero failures. All requested names are resolved; tightening COBOL text assertions and reviewing final generated output.
Final consumer checks found a COBOL warning on a linkage-only text view; changed it to a based working-storage view, preserving warnings-as-errors. Rechecking every COBOL gate program.
Final page and inventory checks pass. Ada focused build needed an absolute native library search path; retrying with LIBRARY_PATH without changing project configuration.
Finished: all ten requested gaps resolved, exactly ten list entries removed and none added. Ada 10 tests, Office.js 28 tests, inventory 12 tests, all Fortran tests, four COBOL programs and the XLL Wine harness passed. Page, generator, TypeScript, ESLint, Prettier, basics and diff checks passed. Full gate remains for factory validation as required.
