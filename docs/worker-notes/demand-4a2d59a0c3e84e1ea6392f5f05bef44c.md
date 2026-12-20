Read PLAN.md, AGENTS.md and provenance before changing workflows.
Check the requested action pins and preserve all workflow inputs and fixture strings.
The release-ci workflow now delegates platform jobs; inspect their pins before choosing the smallest valid change.
Run the focused Node regression tests and the declared project gate, then review the diff.
Updated eleven scoped uses lines; all 102 focused Node tests passed. Project gate is running; recorded the shared-workflow scope decision in NEEDS_OWNER.json.
Gate stopped at the npm workflow self-test: tools/check_npm_workflow.py:160 hardcodes the old setup-node SHA. Required fix is protected by the tools edit prohibition and uses-only scope.
Stopping with eleven scoped pin updates, 89/89 prerequisite tests and 102/102 combined workflow tests passing; owner decision required for the protected npm test and moved shared-workflow pins/test. No protected test or fixture was changed.
