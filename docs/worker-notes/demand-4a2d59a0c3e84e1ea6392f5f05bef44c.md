Read PLAN.md, AGENTS.md and provenance before changing workflows.
Check the requested action pins and preserve all workflow inputs and fixture strings.
The release-ci workflow now delegates platform jobs; inspect their pins before choosing the smallest valid change.
Run the focused Node regression tests and the declared project gate, then review the diff.
Updated eleven scoped uses lines; all 102 focused Node tests passed. Project gate is running; recorded the shared-workflow scope decision in NEEDS_OWNER.json.
