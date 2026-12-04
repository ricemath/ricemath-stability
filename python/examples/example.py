#!/usr/bin/env python3
# Copyright 2026 Kevin J. Rice
"""Print the C example's results through the Python ctypes package."""

import sys

import ricemath_stability as rm

sys.stdout.write(f"euler_load: {rm.euler_load(200000, 1e6, 3000):.15g}\n")
sys.stdout.write(f"secant_yield_stress: {rm.secant_yield_stress(250, 200000, 100, 0.25):.15g}\n")
plate = rm.plate_k_compression(1.5)
sys.stdout.write(f"plate_k_compression: k={plate.k:.15g} m={plate.m:.15g}\n")
sys.stdout.write(f"k_sway: {rm.k_sway(1, 1):.15g}\n")
sys.stdout.write(f"ltb_moment: {rm.ltb_moment(2e5, 8e4, 1e6, 1e4, 1e10, 3000, 1, 1):.15g}\n")
sys.stdout.write(f"euler_load_f32: {rm.euler_load_f32(200000, 1e6, 3000):.6g}\n")
try:
    rm.euler_load(-1, 1e6, 3000)
except rm.InvalidInputError as error:
    sys.stdout.write(
        f"error: code={error.status} kind={error.kind} name={error.kind_name} "
        f"position={error.position} field={error.name}\n",
    )
