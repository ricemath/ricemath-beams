step "Number forms: f64, f32, uncertain, ratio and integer; the list is complete"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_c_number_forms.py --check
nice -n 10 cargo test --offline --locked -j 2 -p ricemath-beams-capi --test number_forms --test number_forms_generated
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-beams-capi
mkdir -p target/capi
cc -std=c99 -Wall -Wextra -Werror -pedantic -I capi/include capi/tests/number_forms.c target/release/libricemath_beams_capi.a -ldl -lpthread -lm -o target/capi/number_forms
target/capi/number_forms
python3 -I tools/gen_python_number_forms.py --check
python3 -I tools/gen_wasm_number_forms.py --check
nice -n 10 cargo build --offline --locked -j 2 --release --target wasm32-unknown-unknown -p ricemath-beams-wasm
node wasm/tests/number-forms.mjs target/wasm32-unknown-unknown/release/ricemath_beams_wasm.wasm
tsc --strict --noEmit --target ES2022 --module NodeNext wasm/tests/number-forms-types.ts
