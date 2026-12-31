# Each language has each function of the C header, or a reason or a gap line (standard-library check).
step "languages: functions of the C header in each language folder"
python3 -I tools/check_language_functions.py --self-test
python3 -I tools/check_language_functions.py
if [ -f target/release/libricemath_stability_capi.so ]; then
  python3 -I tools/check_language_functions.py --exports target/release/libricemath_stability_capi.so
fi
