import sys
p = 'capi/tests/c/propagate.c'
s = open(p).read()
head = s[:s.index('static const entry *find_or_null')]
head = head.replace(
    '#define CHECK(c) do { if (!(c)) { fprintf(stderr, "line %d: %s\\n", __LINE__, #c); exit(1); } } while (0)',
    'static void check(int ok, int line, const char *text) {\n'
    '    if (ok == 0) {\n'
    '        fprintf(stderr, "line %d: %s\\n", line, text);\n'
    '        exit(1);\n'
    '    }\n'
    '}\n'
    '#define CHECK(c) check((c) ? 1 : 0, __LINE__, #c)')
head = head.replace(
    'typedef struct { const char *name; int n, nout; vfn plain; prop_fn prop; } entry;',
    'typedef struct {\n    const char *name;\n    int n;\n    int nout;\n    vfn plain;\n    prop_fn prop;\n} entry;')
head = head.replace('    default: CHECK(0);\n    }\n    return -1;',
                    '    default: break;\n    }\n    CHECK(0);\n    return -1;')
body = open(sys.argv[1]).read()
open(p, 'w').write(head + body)
