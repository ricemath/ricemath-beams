# demand-cce1ad93 worker notes
Review: gate failed because python/LICENSE-MIT and python/LICENSE-APACHE were missing (gate cmp check; pyproject license-files).
Plan: copy the root licence files into python/, run tools/gate.sh, fix any next failure.
- copied licence files; running gate next
- gate started in background with licence files in place
