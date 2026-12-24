program uncertain_smoke
    use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
    use ricemath_stability_uncertain
    implicit none
    type(measured_result) :: r
    real(c_double) :: plain
    integer(c_int32_t) :: code
    code = rm_stability_euler_load(rm_stability_exact(200000.0_c_double), measured(8.0_c_double, 0.0008_c_double), &
        measured(4.0_c_double, 0.0004_c_double), r)
    print *, code, r%value, r%std_dev, r%gradient(1:3), rm_stability_note_image(r)
    code = rm_stability_euler_load(200000.0_c_double, 8.0_c_double, 4.0_c_double, plain)
    print *, code, plain
end program
