Plan: run gen_number_forms.py --write for 6 modules, fill formula/example/reason columns, rerun, then fix readers (tests) that scan src/ so they skip src/generated names.
gen done; links removed for no-form modules; now running checkers for readers
check_fn_docs skips generated; now running rust tests api_names plain_api_unchanged etc
