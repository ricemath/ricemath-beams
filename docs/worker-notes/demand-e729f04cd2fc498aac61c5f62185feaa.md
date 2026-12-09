# Notes: BEAMS-NPM-PUBLISH-JOB-SAFE

- Plan: rewrite .github/workflows/npm.yml (tag npm-v*, workflow_dispatch dry run, publish job with environment npm, npm 11.5.1).
- Plan: add tools/check_npm_workflow.py (stdlib, --self-test) modelled on tools/check_wheels_publish.py.
- Plan: add one call in tools/gate.sh next to the wheels check.
- Plan: run the check, actionlint if present, and the gate prerequisite tests.
