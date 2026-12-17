!> Rejected input gives a code and a detail; the program goes on.
program errors
    use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
    use ricemath_stability
    implicit none

    type(rm_stability_error_detail) :: detail
    real(c_double) :: load
    integer(c_int32_t) :: code

    load = -7
    code = rm_stability_euler_load(-1.0_c_double, 1.0_c_double, 1.0_c_double, load, detail)
    call require(rm_stability_error_kind(code) == RM_STABILITY_INVALID_INPUT, 'kind')
    call require(rm_stability_error_kind_name(code) == 'invalid_input', 'kind name')
    call require(detail%code == code, 'detail code')
    call require(rm_stability_text(detail%field) == 'e', 'field')
    call require(load == -7, 'output not written')

    ! Without the detail argument the C library gets a null pointer.
    code = rm_stability_euler_load(1.0_c_double, 0.0_c_double, 1.0_c_double, load)
    call require(rm_stability_error_kind(code) == RM_STABILITY_INVALID_INPUT, 'no detail')

    code = rm_stability_euler_load(1.0_c_double, 1.0_c_double, 1.0_c_double, load, detail)
    call require(code == RM_STABILITY_OK .and. detail%code == 0 .and. load > 9, 'later call')
    call require(len(rm_stability_version()) > 0, 'version')
    print '(a)', 'errors: ok'

contains

    subroutine require(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what

        if (ok) return
        print '(2a)', 'errors: failed: ', what
        error stop 1
    end subroutine require

end program errors
