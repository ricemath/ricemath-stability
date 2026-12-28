# Euler batch timings

Processor family: Intel Xeon E5-2650 v4 (Broadwell, x86-64, AVX2).
Compiler: rustc 1.100.1 (20ddd0171 2026-11-25).
Selected kernel at measurement: `avx2` (removed since). Build: Cargo release profile, default `std` plus `simd`.
No target CPU flags were set. These numbers do not measure NEON.

Run from the repository root:

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench batch --features simd -- --ignored --nocapture --test-threads=1
```

The program uses the Rust test harness. It needs no benchmark dependency.
It stops with an error if no SIMD kernel is active.
Each row gives nanoseconds per element. Lower is better.
Each time is the median of five samples after one warm-up call.
Each sample processes at least 5,000,000 elements in repeated calls.
The program allocates inputs and outputs before it starts each timer.
It passes slices and results through `black_box` to keep the work in the timed loop.

The scalar loop calls the public scalar function for each element.
The scalar batch uses `batch_force_scalar(true)`.
The SIMD batch uses the processor-selected kernel with that hook off.
All three paths write a full slice of `Result` values.
The times include input checks, output writes and call overhead.
After each path, the program checks every result against the scalar result bits.

Inputs are finite and positive. They repeat a cycle of 17 values.
The modulus starts at 200,000 with a step of 100.
Load inputs use inertia 1,000,000 with a step of 1,000 and length 3,000 with a step of 2.
Stress inputs use slenderness 100 with a step of 0.25.
Slenderness inputs use stress 250 with a step of 0.5.

| Function | Type | Elements | Scalar loop (ns/element) | Scalar batch (ns/element) | SIMD batch (ns/element) |
|---|---|---:|---:|---:|---:|
| euler_load_batch | f32 | 64 | 5.465 | 6.347 | 7.989 |
| euler_load_batch | f32 | 1000 | 4.539 | 8.478 | 10.505 |
| euler_load_batch | f32 | 100000 | 5.235 | 10.221 | 9.961 |
| euler_stress_batch | f32 | 64 | 4.046 | 4.708 | 6.058 |
| euler_stress_batch | f32 | 1000 | 3.714 | 7.589 | 5.769 |
| euler_stress_batch | f32 | 100000 | 3.824 | 8.097 | 5.823 |
| euler_slenderness_batch | f32 | 64 | 4.789 | 5.442 | 7.538 |
| euler_slenderness_batch | f32 | 1000 | 4.655 | 9.685 | 7.617 |
| euler_slenderness_batch | f32 | 100000 | 4.578 | 8.103 | 7.332 |
| euler_load_batch | f64 | 64 | 7.880 | 8.486 | 9.188 |
| euler_load_batch | f64 | 1000 | 6.135 | 7.430 | 9.103 |
| euler_load_batch | f64 | 100000 | 5.956 | 7.626 | 9.453 |
| euler_stress_batch | f64 | 64 | 5.469 | 5.662 | 7.100 |
| euler_stress_batch | f64 | 1000 | 5.301 | 5.439 | 6.609 |
| euler_stress_batch | f64 | 100000 | 5.288 | 5.530 | 6.743 |
| euler_slenderness_batch | f64 | 64 | 8.333 | 10.809 | 12.960 |
| euler_slenderness_batch | f64 | 1000 | 9.043 | 13.536 | 12.472 |
| euler_slenderness_batch | f64 | 100000 | 8.221 | 8.455 | 12.605 |

Cause and result. The arithmetic of one element is a few multiplies and divides, and its cost is
small next to the result type: each lane writes a `Result<T, Error>` and needs its own input
check. The AVX2 path added a pass over memory (inputs to a 64-lane buffer, then a per-lane check and
copy into `Result`) on top of that work, so it could not win (cause c). One repair was tried: check
a whole group of inputs and results in one branch-free pass and write `Ok` values directly. It was
slower still (SIMD batch 6.6 to 14.6 ns per element in the repeat run, against 3.9 to 11.4 before),
so it was reverted. Rule 3 of the task then applies: no kernel was faster than the plain loop at
1000 elements, so no kernel keeps an AVX2 path. The AVX2 module `src/simd/x86_64.rs` is removed.
On x86-64 the feature `simd` uses the scalar kernel; the table above is the last AVX2
measurement (before) and the scalar batch column is the speed of the code that now runs.
The NEON kernel has no measurement here and is unchanged.
Times can change with processor load and clock speed. The shared machine gave a spread of about
30 percent between runs; the median of five samples is in each cell.

To check the table format and README text without running timings:

```sh
nice -n 10 cargo test --offline --locked -j 2 --bench batch
```

`measured_table_covers_every_case` checks all 18 rows and their three positive times.
`readme_explains_simd` checks the feature instructions and the result-bit statement.
Both checks run in `tools/gate.sh`. The timing test stays ignored unless requested.

## Plain scalar calls before uncertainty support

Measured the unchanged scalar implementation with rustc 1.100.1, Cargo release profile,
default `std`, no target CPU flags and no added dependency.
The three Euler calls are the baseline used by the existing batch benchmark; usage
telemetry is unavailable, so this selection is a representative baseline rather than
a measured popularity ranking.

```sh
nice -n 10 cargo test --offline --locked -j 2 --release --bench plain_calls -- --ignored --nocapture --test-threads=1
```

Each value is the median of five samples, each with 1,000,000 calls. Inputs and returned
results pass through `black_box`; validation and call overhead are included.
Inputs are E=200000, I=100, length=3000 for load, slenderness=100 for stress,
and stress=250 for slenderness. Units must be consistent. Times vary with load and
clock speed and are not performance guarantees. The ordinary gate leaves timing ignored.

| Function | f64 ns/call | f32 ns/call |
|---|---:|---:|
| `euler_load` | 19.937 | 13.450 |
| `euler_stress` | 13.166 | 8.891 |
| `euler_slenderness` | 12.104 | 9.814 |
