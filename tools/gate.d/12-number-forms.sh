step "Number forms: f64, f32, uncertain, ratio and integer"
python3 -I tools/gen_number_forms.py --check --complete
python3 -I tools/gen_capi_forms.py --check
python3 -I tools/gen_python_forms.py --check
python3 -I tools/gen_wasm_forms.py --check
nice -n 10 cargo build --offline --locked -j 2 --release -p ricemath-stability-wasm --target wasm32-unknown-unknown
STABILITY_WASM=target/wasm32-unknown-unknown/release/ricemath_stability_wasm.wasm node --test wasm/tests/number-forms.mjs
