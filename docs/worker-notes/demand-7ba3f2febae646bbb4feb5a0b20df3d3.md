# Worker notes demand-7ba3f2fe
Plan: read src/plate.rs and src/solve.rs at the mutant lines, write tests in tests/mutants_5_plate_solve.rs that kill MISSED mutants,
document equivalent ones and TIMEOUT loop limits in docs/mutants/5-plate-solve.md, run gate.
- read source and row-4 doc; row 4 listed all 13 as equivalent; trying f32 large-alpha clamped and free-edge error cases by hand mutation
- killed 301 >= by f32 alpha 138217.11 (m differs by 128); now trying 394/399 mutants
- killed 394 != by alpha 0.001 nu 0.3 (real Err, mutant Ok above hi); now 399
- 301 >= differs only at f32 alpha 138217.11 where real k is itself not least (mode 206197/206323 smaller): no principled test; documenting. Kept 394 test. Writing doc next.
- 2026-12-07T10:52:15Z launcher: no commit for 60 s; 271 s elapsed. Files changed so far: docs/mutants/5-plate-solve.md, docs/worker-notes/demand-7ba3f2febae646bbb4feb5a0b20df3d3.md, tests/mutants_5_plate_solve.rs.
- 2026-12-07T10:53:16Z launcher: no commit for 60 s; 331 s elapsed. Files changed so far: docs/mutants/5-plate-solve.md, docs/worker-notes/demand-7ba3f2febae646bbb4feb5a0b20df3d3.md, tests/mutants_5_plate_solve.rs.
- 2026-12-07T10:54:16Z launcher: no commit for 60 s; 392 s elapsed. Files changed so far: docs/mutants/5-plate-solve.md, docs/worker-notes/demand-7ba3f2febae646bbb4feb5a0b20df3d3.md, tests/mutants_5_plate_solve.rs.
- 2026-12-07T10:55:17Z launcher: no commit for 60 s; 452 s elapsed. Files changed so far: docs/mutants/5-plate-solve.md, docs/worker-notes/demand-7ba3f2febae646bbb4feb5a0b20df3d3.md, tests/mutants_5_plate_solve.rs.
- gate GREEN; cargo-mutants rerun not done (time budget, shell approval refused the long run); stop here
