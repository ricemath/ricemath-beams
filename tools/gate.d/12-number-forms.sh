step "Number forms: f64, f32, uncertain, ratio and integer; the list is complete"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-beams-capi --test number_forms --test number_forms_generated
