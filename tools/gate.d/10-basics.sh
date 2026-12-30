# Basic repository rules, the parts list and the pkg-config file of the C library.
step "basics: files, versions, workflows, links, words, package (standard-library check)"
python3 -I tools/check_basics.py --self-test
python3 -I tools/check_basics.py
step "C library: parts list, pkg-config file and an example built with its flags"
basics_tmp=$(mktemp -d)
python3 -I tools/make_sbom.py ricemath-stability-capi "$basics_tmp/capi.cdx.json"
python3 -c 'import json,sys; d=json.load(open(sys.argv[1])); assert d["bomFormat"]=="CycloneDX" and d["components"]' "$basics_tmp/capi.cdx.json"
mkdir -p "$basics_tmp/pkg/include" "$basics_tmp/pkg/lib"
cp capi/include/*.h "$basics_tmp/pkg/include/"
cp target/release/libricemath_stability_capi.so "$basics_tmp/pkg/lib/" 2>/dev/null || cp target/release/libricemath_stability_capi.dylib "$basics_tmp/pkg/lib/"
python3 -I tools/c_pkg_config.py "$basics_tmp/pkg" ricemath_stability_capi
export PKG_CONFIG_PATH="$basics_tmp/pkg/lib/pkgconfig"
# shellcheck disable=SC2046
cc -std=c99 capi/examples/example.c $(pkg-config --cflags --libs ricemath_stability_capi) -o "$basics_tmp/example"
LD_LIBRARY_PATH="$basics_tmp/pkg/lib" "$basics_tmp/example" > "$basics_tmp/example.out"
test -s "$basics_tmp/example.out"
diff -u target/capi/example.expected "$basics_tmp/example.out"
