SVERIF definitions of done, written from the inputs only, 2026-12-06, base 7259cb77c44e60a11e8df3d94b7622313c51cc65

Input limits: derived from PLAN.md scope, design points, validation routes and Later;
all 18 spec files; PROVENANCE.md; Rust root re-export declarations; the C header;
and filtered public declarations in wasm/, go/, go/cgo/ and python/ricemath_stability/.
SKIPPED: upstream texts and pinned upstream documentation were unavailable among
repository copies; network access is prohibited for this run. No upstream source,
implementation body, fixture value, oracle source or test body was read.
A signature filter accidentally exposed Go test function names, without bodies;
these names supplied no criteria. No tests were run before this checklist was written.
The required gate subsequently runs tests; its outcome is validation of this document's
change, not evidence that the definitions below are satisfied. This document gives
SVERIF-2 obligations, not implementation findings or a grade.

Each numbered row means: Given its cited input contract, when its check is performed,
then the stated observable result must hold. All float checks cover f32 and f64 unless
explicitly restricted. Spec references identify fields, not unread source locators.
Fresh points are selected by SVERIF-2 after this document is fixed: round inputs to the
caller type, exclude existing fixture tuples, include ordinary and difficult points,
and record the tuple, precision, expected value, actual value and applicable bound.
O means independent mpmath at 60 digits; X means the spec's independent numpy/scipy
route where available, never the crate as oracle. Use the spec's route tolerance and
PLAN.md D10 bound policy; do not invent a bound where a spec omits one: report the
missing bound and obtain it independently from the prescribed mirror policy before
giving a numerical pass. Treat cancellation in direct X formulas as a route limitation,
record it, and retain O. Integer modes are exact except where the spec expressly
permits ties. A check with unavailable tooling or sources is SKIPPED, never a pass.

The original scope is the 21 functions in D1.1–D1.8. The other spec items are present
contracts to verify, even where PLAN.md's Later paragraph is stale. Binding coverage
is frozen to declarations present at the base: an absent binding or a function reserved
for an open binding row is not a finding. SVERIF-2 must distinguish a contract failure
in an existing export from an unfinished surface. No task-service state was consulted.

| Id | Statement (observable Then) | Input | SVERIF-2 check (When) |
|---|---|---|---|
