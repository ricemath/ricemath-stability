program column
    use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
    use ricemath_stability
    implicit none

    ! A steel column in newtons and metres.
    real(c_double), parameter :: e = 200.0e9_c_double
    real(c_double), parameter :: i = 8.0e-6_c_double
    real(c_double), parameter :: l_eff = 3.0_c_double
    real(c_double) :: load
    integer(c_int32_t) :: code
    type(rm_stability_error_detail) :: detail

    code = rm_stability_euler_load(e, i, l_eff, load, detail)
    if (code /= RM_STABILITY_OK) error stop 'unexpected error'
    print '(a,f0.1,a)', 'Euler load: ', load / 1000, ' kN'

    ! A length of zero is not accepted.
    code = rm_stability_euler_load(e, i, 0.0_c_double, load, detail)
    if (code /= RM_STABILITY_OK) then
        print '(4a)', 'Error: ', rm_stability_error_kind_name(code), ' in ', &
            rm_stability_text(detail%field)
    end if
end program column
