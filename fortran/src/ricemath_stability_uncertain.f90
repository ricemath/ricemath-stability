!> Numbers with an uncertainty: the generic names of the plain functions also take type(measured).
!!
!! Use this module instead of ricemath_stability. The plain procedures stay specific procedures of
!! each generic name, so a plain call does not change. The uncertain call calls the C functions
!! with the ending _propagate.
module ricemath_stability_uncertain
    use, intrinsic :: iso_c_binding, only: c_char, c_double, c_int32_t
    use ricemath_stability, rm_plain_euler_load => rm_stability_euler_load, &
        rm_plain_euler_stress => rm_stability_euler_stress, &
        rm_plain_euler_slenderness => rm_stability_euler_slenderness
    implicit none
    public

    !> A nominal value and its standard deviation, in the unit of the input.
    type :: measured
        real(c_double) :: value = 0
        real(c_double) :: std_dev = 0
    end type measured

    integer, parameter :: RM_NOTE_NONE = 0
    integer, parameter :: RM_NOTE_NEAR_LIMIT = 1
    integer, parameter :: RM_NOTE_UNAVAILABLE = 2
    integer, parameter :: RM_MAX_INPUTS = 4

    !> The result of one output: value, std_dev, gradient (one entry per input) and note.
    type :: measured_result
        real(c_double) :: value = 0
        real(c_double) :: std_dev = 0
        real(c_double) :: gradient(RM_MAX_INPUTS) = 0
        integer :: n_inputs = 0
        !> 0 is no note, else kind + 256 * (input position + 1).
        integer(c_int32_t) :: note = 0
        character(len=16) :: names(RM_MAX_INPUTS) = ''
    end type measured_result

    interface
        function rm_c_euler_load_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
                out_grad, detail) bind(c, name="rm_stability_euler_load_propagate") result(code)
            import :: c_double, c_int32_t, rm_stability_error_detail
            real(c_double), intent(in) :: value(*), std_dev(*)
            real(c_double), intent(in), optional :: corr(*)
            real(c_double), intent(inout) :: out_value, out_std_dev, out_grad(*)
            integer(c_int32_t), intent(inout) :: out_note
            type(rm_stability_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function rm_c_euler_load_propagate
        function rm_c_euler_stress_propagate(value, std_dev, corr, out_value, out_std_dev, out_note, &
                out_grad, detail) bind(c, name="rm_stability_euler_stress_propagate") result(code)
            import :: c_double, c_int32_t, rm_stability_error_detail
            real(c_double), intent(in) :: value(*), std_dev(*)
            real(c_double), intent(in), optional :: corr(*)
            real(c_double), intent(inout) :: out_value, out_std_dev, out_grad(*)
            integer(c_int32_t), intent(inout) :: out_note
            type(rm_stability_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function rm_c_euler_stress_propagate
        function rm_c_euler_slenderness_propagate(value, std_dev, corr, out_value, out_std_dev, &
                out_note, out_grad, detail) bind(c, name="rm_stability_euler_slenderness_propagate") &
                result(code)
            import :: c_double, c_int32_t, rm_stability_error_detail
            real(c_double), intent(in) :: value(*), std_dev(*)
            real(c_double), intent(in), optional :: corr(*)
            real(c_double), intent(inout) :: out_value, out_std_dev, out_grad(*)
            integer(c_int32_t), intent(inout) :: out_note
            type(rm_stability_error_detail), intent(out), optional :: detail
            integer(c_int32_t) :: code
        end function rm_c_euler_slenderness_propagate
    end interface
    private :: rm_c_euler_load_propagate, rm_c_euler_stress_propagate, &
        rm_c_euler_slenderness_propagate

    !> The plain functions stay specific procedures of the generic names.
    interface rm_stability_euler_load
        procedure rm_plain_euler_load
        module procedure rm_stability_euler_load_u
    end interface rm_stability_euler_load
    interface rm_stability_euler_stress
        procedure rm_plain_euler_stress
        module procedure rm_stability_euler_stress_u
    end interface rm_stability_euler_stress
    interface rm_stability_euler_slenderness
        procedure rm_plain_euler_slenderness
        module procedure rm_stability_euler_slenderness_u
    end interface rm_stability_euler_slenderness

contains

    !> An input with no uncertainty.
    pure function rm_stability_exact(value) result(m)
        real(c_double), intent(in) :: value
        type(measured) :: m

        m = measured(value, 0.0_c_double)
    end function rm_stability_exact

    !> The text of a note: empty, "near_limit: <input>" or "unavailable: <reason>".
    function rm_stability_note_image(r) result(text)
        type(measured_result), intent(in) :: r
        character(len=:), allocatable :: text
        integer :: kind, pos

        kind = iand(r%note, 255_c_int32_t)
        pos = int(r%note / 256_c_int32_t)
        select case (kind)
        case (RM_NOTE_NEAR_LIMIT)
            if (pos >= 1 .and. pos <= r%n_inputs) then
                text = 'near_limit: ' // trim(r%names(pos))
            else
                text = 'near_limit: seam'
            end if
        case (RM_NOTE_UNAVAILABLE)
            text = 'unavailable: jump at a seam'
        case default
            text = ''
        end select
    end function rm_stability_note_image

    function rm_stability_euler_load_u(e, i, l_eff, out, detail, corr) result(code)
        type(measured), intent(in) :: e, i, l_eff
        type(measured_result), intent(out) :: out
        type(rm_stability_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(3, 3)
        integer(c_int32_t) :: code

        out%n_inputs = 3
        out%names(1:3) = ['e    ', 'i    ', 'l_eff']
        code = rm_c_euler_load_propagate([e%value, i%value, l_eff%value], &
            [e%std_dev, i%std_dev, l_eff%std_dev], corr, out%value, out%std_dev, &
            out%note, out%gradient, detail)
    end function rm_stability_euler_load_u

    function rm_stability_euler_stress_u(e, slenderness, out, detail, corr) result(code)
        type(measured), intent(in) :: e, slenderness
        type(measured_result), intent(out) :: out
        type(rm_stability_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(2, 2)
        integer(c_int32_t) :: code

        out%n_inputs = 2
        out%names(1:2) = ['e          ', 'slenderness']
        code = rm_c_euler_stress_propagate([e%value, slenderness%value], &
            [e%std_dev, slenderness%std_dev], corr, out%value, out%std_dev, &
            out%note, out%gradient, detail)
    end function rm_stability_euler_stress_u

    function rm_stability_euler_slenderness_u(e, stress, out, detail, corr) result(code)
        type(measured), intent(in) :: e, stress
        type(measured_result), intent(out) :: out
        type(rm_stability_error_detail), intent(out), optional :: detail
        real(c_double), intent(in), optional :: corr(2, 2)
        integer(c_int32_t) :: code

        out%n_inputs = 2
        out%names(1:2) = ['e     ', 'stress']
        code = rm_c_euler_slenderness_propagate([e%value, stress%value], &
            [e%std_dev, stress%std_dev], corr, out%value, out%std_dev, &
            out%note, out%gradient, detail)
    end function rm_stability_euler_slenderness_u

end module ricemath_stability_uncertain
