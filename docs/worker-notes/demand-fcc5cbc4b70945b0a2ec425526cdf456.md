Plan: run gen_number_forms.py --write for 6 modules, fill formula/example/reason columns, rerun, then fix readers (tests) that scan src/ so they skip src/generated names.
gen done; links removed for no-form modules; now running checkers for readers
check_fn_docs skips generated; now running rust tests api_names plain_api_unchanged etc
- 2026-12-31T23:12:56Z launcher: no commit for 60 s; 182 s elapsed. Files changed so far: docs/number-forms/continuous.tsv, docs/number-forms/influence.tsv, docs/number-forms/moving.tsv, docs/number-forms/search.tsv, docs/number-forms/stiffness.tsv, docs/number-forms/whole_task.tsv, docs/worker-notes/demand-fcc5cbc4b70945b0a2ec425526cdf456.md, src/generated/influence.rs, src/generated/moving.rs, src/generated/whole_task.rs, src/influence.rs, src/moving.rs.
all focused checks green; committing
