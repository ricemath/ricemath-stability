# Assistant examples and search use the same compiled library as the Python package tests.
step "assistant: coverage, examples, questions and packaged catalog"
export PYTHONPATH="$PWD/python"
export PYTHONDONTWRITEBYTECODE=1
export RICEMATH_STABILITY_LIB="$PWD/target/release/libricemath_stability_capi.so"
python3 tools/check_assistant.py pyrmathstability --self-test
python3 tools/check_assistant.py pyrmathstability
python3 -m pytest -q -p no:cacheprovider python/tests/test_assistant.py
