# tools/oracle

Python tools that make the fixtures. They need mpmath, numpy and scipy (the owner-approved oracle
environment `ricemath-oracles`; no other virtual environment). The gate does not run them; it checks
their output with `tools/check_fixtures.py`.

| File | Job |
|---|---|
| `formulas.py` | Route O (each stated formula, or the root of each stated equation by mpmath bisection, at 60 digits) and route S (an independent mpmath calculation: Rayleigh quotients by `mpmath.quad`, the beam-column equation by `mpmath.expm` with a shooting condition, the stability-function determinants of a column with end springs, the characteristic equation of the twist equation, `mpmath.polyroots`, a search over the half-wave numbers). |
| `mirror.py` | A float64 and float32 mirror (numpy scalars) of the method of the seed code and of each stub module doc. It sets the tolerance factor `k` of each fixture row. It is not code under test. |
| `gen_fixtures.py` | The cases, the input error rows, the scales and the tolerance factors; route X (numpy and `scipy.optimize.brentq`). Writes `cases.tsv`, `cases_f32.tsv` and `MANIFEST`. It stops when routes O and S differ by more than 1e-30 of the value, or when the oracle and the mirror do not agree on a finite result. |

Run from the repository root (about 45 seconds):

```
nice -n 10 /home/kevin/my_code/ricemath-oracles/bin/python -I tools/oracle/gen_fixtures.py --date YYYY-MM-DD
python3 -I tools/check_fixtures.py
```

A change of `formulas.py`, `mirror.py` or `gen_fixtures.py` changes their sha256 in `MANIFEST`, so the gate
fails until the generator is run again. Function rows do not run it and do not edit this directory.
