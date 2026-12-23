Read the repository plan and provenance before changing the Excel uncertainty bindings.
Inspect existing add-in and XLL implementations and reference tests to identify remaining task gaps.
Keep plain APIs unchanged, use repository generators, and validate focused tests followed by tools/gate.sh.
Added reference and edge-case tests first; they fail until the Excel _U exports exist. Next implement the six influence wrappers and XLL registration.
