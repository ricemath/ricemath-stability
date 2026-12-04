% EXAMPLE Elastic mechanics in N and mm through the C library.
% Copyright (c) 2026 Kevin J. Rice
load_value = ricemath.stability.euler_load(200000, 1e6, 3000);
fprintf('euler_load: %.12g\n', load_value);
stress = ricemath.stability.secant_yield_stress(250, 200000, 100, 0.2);
fprintf('secant_yield_stress: %.12g\n', stress);
plate = ricemath.stability.plate_k_compression(2.4);
fprintf('plate_k_compression: k=%.12g m=%.12g\n', plate.out_k, plate.out_m);
factor = ricemath.stability.k_sway(1, 1);
fprintf('k_sway: %.12g\n', factor);
load_single = ricemath.stability.euler_load(single(200000), single(1e6), single(3000));
fprintf('euler_load_single: %.12g\n', load_single);
[result, err] = ricemath.stability.euler_load(-1, 1, 1);
fprintf('error: status=%.12g kind=%s field=%s\n', err.status, err.kind_name, err.field);
