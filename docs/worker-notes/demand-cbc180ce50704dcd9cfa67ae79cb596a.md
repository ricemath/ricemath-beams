I will extract the wheel build and replay jobs into a reusable workflow and preserve the publishing contract.
I will add platform coverage, source-package validation, and workflow regression checks within the assigned scope.
I will read the repository rules and existing configuration before editing, then run focused checks and the project gate.
Read the shared test workflow and wheel publishing contracts; the current wheel replay requires both the pyo3 module and a separately built C library, including in a source install.
