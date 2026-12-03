This attempt addresses the 400-line post-check budget for the Go plate and torsional port.
I will preserve the existing implementations and replay coverage while reusing existing Go helpers.
I will change the four task files, run focused Go tests, and run the declared project gate.
Consolidated all eight replays into one table and omitted optional property ports to meet the post-check budget.
The first focused race run passed. The final table keeps all fixture rows; redundant manual checks are removed before final validation.
Focused race tests passed with all 431 fixture rows. The gate reached Go staticcheck but its default cache is read-only; retrying with caches under /tmp.
Finished: 393 Go lines plus 7 note lines meet the 400-line budget; 431 fixture rows and all 40 API mappings pass, and the complete gate exits zero with GATE GREEN.
