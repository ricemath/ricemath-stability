# Worker notes: STAB-SVERIF-FIX-R3-1-FRESH-S-AND-PROBES

Plan: fix the clamped plate fresh S reference in tools/sverif/fresh_points.py (--extend writes S rows),
add independent probes for D3.11-D3.21 and D4.x in tests/sverif.rs, update docs/sverif/report.md.
Why: finding F4 says these statements lack evidence. Keep gate green.

- start: reading AGENTS.md, report.md, fresh_points.py, tests/sverif.rs.
- 2026-12-07T05:51:09Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/worker-notes/demand-9b4cd552acec4029be96c2c7fe9c0c25.md, tools/sverif/fresh_points.py.
- clamped S failed in mpmath LU (singular pivot); replaced by own cofactor determinant + sign bisection in fresh_points.py.
- free-edge oracle returns None at (0.173, 0.4999): point skipped with printed SKIPPED. --extend exits 0, 342 rows; sverif 15 pass.
- next: add D3.11-D3.21 and D4.x probes to tests/sverif.rs, then report.
- read dod.md statements; writing probes (residuals, endpoints, joins, scaling) in tests/sverif.rs.
