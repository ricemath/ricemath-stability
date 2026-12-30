# Provenance

Sources an agent may read for this repository. Add a row here first, after a licence check.

| Source | Version | Licence | May read | Use |
|---|---|---|---|---|
| mpmath | 1.4.1 | BSD-3-Clause | documentation | the oracle (routes O and S), imported by `tools/oracle/formulas.py` |
| numpy | 2.5.5 | BSD-3-Clause | documentation | the float64 and float32 mirror of the methods in the generator (tolerance factors); route X values (float64 closed forms, polynomial roots) |
| scipy (`optimize.brentq`) | 1.18.1 | BSD-3-Clause | documentation | route X values; called only, source not read |
| Timoshenko and Gere, Theory of Elastic Stability; Timoshenko and Woinowsky-Krieger, Theory of Plates and Shells; Young and Budynas, Roark's Formulas for Stress and Strain; Julian and Lawrence (1959, the alignment chart equations); J. B. Johnson (the parabolic column formula) | as published | books and papers (cite, no text copied) | text | the methods; not read for the seed (`read: none`), not on the machine of the seed session |
<!-- parts -->

## Citations

The methods of the library come from these sources. The "Read" column says whether the authors read the
source for this repository. The value `none` means that nobody read it. A citation has a locator
(chapter, page or equation) only when someone read the source; no locator is recorded here.

| Citation | Method | Read | Locator |
|---|---|---|---|
| S. P. Timoshenko and J. M. Gere, *Theory of Elastic Stability* | column, torsional, beam and plate buckling | none | missing |
| S. P. Timoshenko and S. Woinowsky-Krieger, *Theory of Plates and Shells* | plate buckling | none | missing |
| W. C. Young and R. G. Budynas, *Roark's Formulas for Stress and Strain* | stress and stability formulas | none | missing |
| L. Euler, the elastic column | Euler load and stress | none | missing |
| J. B. Johnson, the parabolic column formula | Johnson stress | none | missing |
| O. G. Julian and L. S. Lawrence, the alignment chart equations | effective length factors | none | missing |
| Ramberg and Osgood, the stress-strain curve | tangent modulus (module only, not in the crate root) | none | missing |
| mpmath, numpy and scipy | values for the tests (called, source not read) | none | missing |

The Rust code is written new from the mathematics: the Euler load of a pinned column, the secant formula
from the beam-column equation, the Johnson parabola from the two touch conditions with the Euler curve,
the alignment chart equations (checked by an independent derivation: a column with rotational end springs
`2 / G` (braced) and `6 / G` (sway) and the stability functions `s` and `s c`), the twist equation of an
open section, the coupled flexural-torsional determinant, the buckling condition of a simply supported
plate, and the beam-column equation with a uniform load, a point load and end moments. Each relation was
checked by an independent mpmath route before it was written in a stub (largest difference 4e-41 of the
value over 534 values).

The oracle Python environment (mpmath 1.4.1, numpy 2.5.5, scipy 1.18.1) is the owner-approved oracle
environment of 2026-11-30. Its packages were called for values only; their source was not read to write
the Rust code. The other packages of that environment (fluids, ht, gsw, acoustics, miepython) were not
used: none of them has stability functions.

No design standard (AISC, ACI, Eurocode, ASCE 7, ISO) was read or used, and no table, factor or clause of
one is in this repository (owner decision D13). PyNite (MIT), OpenSees and other structural programs: no
code of them was read or copied for this repository.

Do not read (owner rule, see `AGENTS.md`): Numerical Recipes (any edition, also its code), GSL and any other
GPL or LGPL code. Their existence may be named; their text and code may not be read or copied.

Statement: the authors did not read, translate or run the source or tests of any LGPL or GPL library, of
Numerical Recipes or of a structural analysis program while writing this repository. Nothing was
downloaded.
| https://raw.githubusercontent.com/ricemath/ricemath-roots/15fc77b485c44db343662499f8178473234f911f/docs/ci-template.md | 2026-12-22 | fd27fba2d1f377fa133f9e04ce338f3efc3375f7e29fa2ee2d6e354e838ae625 | docs/sources/ci-template/ci-template.md |
