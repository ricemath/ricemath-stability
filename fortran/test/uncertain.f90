!> Uncertain calls under the plain names: the reference table, the correlation matrix, notes and errors.
!! Usage: uncertain [path of tests/data/uncertain_reference.tsv]
program uncertain
    use, intrinsic :: iso_c_binding, only: c_double, c_int32_t
    use ricemath_stability_uncertain
    use uncertain_dispatch
    implicit none

    integer :: failures = 0, rows = 0

    call reference_rows()
    call correlation_matrix()
    call near_limit_note()
    call unavailable_note()
    call error_status()
    call require(rows >= 150, 'reference rows were read')
    if (failures > 0) error stop 1
    print '(a)', 'UNCERTAIN OK'

contains

    subroutine require(ok, what)
        logical, intent(in) :: ok
        character(len=*), intent(in) :: what

        if (ok) return
        failures = failures + 1
        print '(2a)', 'uncertain: failed: ', what
    end subroutine require

    !> Read the n numbers of a comma list.
    subroutine numbers(text, n, x)
        character(len=*), intent(in) :: text
        integer, intent(in) :: n
        real(c_double), intent(out) :: x(n)
        character(len=len(text)) :: copy
        integer :: k

        copy = text
        do k = 1, len(copy)
            if (copy(k:k) == ',') copy(k:k) = ' '
        end do
        read (copy, *) x
    end subroutine numbers

    !> Split a line at its tabs into the first six fields.
    subroutine fields(line, f)
        character(len=*), intent(in) :: line
        character(len=*), intent(out) :: f(6)
        integer :: first, k, n, last

        f = ''
        last = len_trim(line)
        first = 1
        n = 1
        do k = 1, last + 1
            if (k > last) then
                if (n <= 6) f(n) = line(first:last)
            else if (line(k:k) == achar(9)) then
                if (n <= 6) f(n) = line(first:k - 1)
                n = n + 1
                first = k + 1
            end if
        end do
    end subroutine fields

    integer function count_items(text)
        character(len=*), intent(in) :: text
        integer :: k

        count_items = 1
        do k = 1, len_trim(text)
            if (text(k:k) == ',') count_items = count_items + 1
        end do
    end function count_items

    logical function close_to(got, want, scale)
        real(c_double), intent(in) :: got, want, scale

        close_to = abs(got - want) <= 1.0e-9_c_double * abs(want) + 1.0e-9_c_double * scale
    end function close_to

    subroutine reference_rows()
        character(len=4096) :: line, f(6), path
        real(c_double) :: v(8), u(8), g(16), want_sd, plain(2), scale
        type(measured_result) :: r(2)
        integer(c_int32_t) :: code
        integer :: unit, ios, n, k, j, n_out
        logical :: known

        path = '../tests/data/uncertain_reference.tsv'
        if (command_argument_count() > 0) call get_command_argument(1, path)
        open (newunit=unit, file=trim(path), status='old', action='read', iostat=ios)
        call require(ios == 0, 'open the reference table')
        if (ios /= 0) return
        do
            read (unit, '(a)', iostat=ios) line
            if (ios /= 0) exit
            if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
            call fields(line, f)
            n = count_items(f(2))
            call numbers(trim(f(2)), n, v(1:n))
            call numbers(trim(f(3)), n, u(1:n))
            call numbers(trim(f(5)), count_items(f(5)), g)
            read (f(6), *) want_sd
            call call_both(trim(f(1)), v(1:n), u(1:n), trim(f(4)) == 'linked', plain, code, r, n_out, known)
            call require(known, trim(f(1)) // ': the function is in the binding')
            if (.not. known) cycle
            rows = rows + 1
            call require(code == 0, trim(f(1)) // ': status')
            call require(count_items(f(5)) == n, trim(f(1)) // ': gradient length')
            do j = 1, n_out
                call require(r(j)%value == plain(j), trim(f(1)) // ': value has the bits of the plain result')
                ! The table holds the gradient and std_dev of the first output only.
                if (j > 1) cycle
                scale = 0
                do k = 1, n
                    call require(close_to(r(j)%gradient(k), g(k), 0.0_c_double), &
                        trim(f(1)) // ': gradient')
                    scale = scale + abs(r(j)%gradient(k) * u(k))
                end do
                call require(close_to(r(j)%std_dev, want_sd, scale), trim(f(1)) // ': std_dev ' // trim(f(4)))
            end do
        end do
        close (unit)
    end subroutine reference_rows

    !> No matrix and the identity matrix agree; a matrix with a link follows the variance formula.
    subroutine correlation_matrix()
        type(measured_result) :: none, ident, linked
        real(c_double) :: id(2, 2), lk(2, 2), g1, g2, u1, u2, variance
        integer(c_int32_t) :: code

        id = reshape([1.0_c_double, 0.0_c_double, 0.0_c_double, 1.0_c_double], [2, 2])
        lk = reshape([1.0_c_double, 0.5_c_double, 0.5_c_double, 1.0_c_double], [2, 2])
        u1 = 20
        u2 = 0.01_c_double
        code = rm_stability_euler_stress(measured(200000.0_c_double, u1), measured(100.0_c_double, u2), none)
        call require(code == 0, 'no matrix: status')
        code = rm_stability_euler_stress(measured(200000.0_c_double, u1), measured(100.0_c_double, u2), &
            ident, corr=id)
        call require(code == 0, 'identity: status')
        call require(none%std_dev == ident%std_dev, 'no matrix equals the identity matrix')
        code = rm_stability_euler_stress(measured(200000.0_c_double, u1), measured(100.0_c_double, u2), &
            linked, corr=lk)
        call require(code == 0, 'linked: status')
        g1 = none%gradient(1)
        g2 = none%gradient(2)
        variance = (g1 * u1)**2 + (g2 * u2)**2 + 2 * 0.5_c_double * g1 * g2 * u1 * u2
        call require(abs(linked%std_dev - sqrt(variance)) <= 1.0e-9_c_double * sqrt(variance), &
            'linked agrees with the variance formula')
    end subroutine correlation_matrix

    subroutine near_limit_note()
        type(measured_result) :: r
        integer(c_int32_t) :: code

        ! e is 1 with std_dev 0.6: e - 2 std_dev is below zero.
        code = rm_stability_euler_load(measured(1.0_c_double, 0.6_c_double), &
            rm_stability_exact(1.0_c_double), rm_stability_exact(10.0_c_double), r)
        call require(code == RM_STABILITY_OK, 'near_limit gives the success status')
        call require(r%std_dev > 0, 'near_limit gives the full result')
        call require(rm_stability_note_image(r) == 'near_limit: e', 'near_limit note text')
        code = rm_stability_euler_load(rm_stability_exact(1.0_c_double), rm_stability_exact(1.0_c_double), &
            rm_stability_exact(10.0_c_double), r)
        call require(code == 0 .and. r%std_dev == 0 .and. rm_stability_note_image(r) == '', 'exact inputs')
    end subroutine near_limit_note

    subroutine unavailable_note()
        type(measured_result) :: r

        ! The Euler functions have no seam. A jump note is read as the C library writes it.
        r%n_inputs = 2
        r%note = RM_NOTE_UNAVAILABLE
        call require(index(rm_stability_note_image(r), 'unavailable: ') == 1, 'unavailable note has a reason')
        call require(len(rm_stability_note_image(r)) > len('unavailable: '), 'unavailable reason is not empty')
    end subroutine unavailable_note

    subroutine error_status()
        type(measured_result) :: r, r2
        type(rm_stability_error_detail) :: detail
        integer(c_int32_t) :: code
        real(c_double) :: zero, bad(3)
        integer :: k

        zero = 0
        bad = [-1.0_c_double, huge(1.0_c_double), zero]
        bad(2) = bad(2) * 2
        bad(3) = zero / zero
        do k = 1, 3
            code = rm_stability_euler_load(measured(1.0_c_double, bad(k)), rm_stability_exact(1.0_c_double), &
                rm_stability_exact(10.0_c_double), r, detail)
            call require(code /= 0, 'bad std_dev gives an error')
            call require(rm_stability_text(detail%field) == 'std_dev', 'the error names std_dev')
        end do
        code = rm_stability_euler_load(measured(-1.0_c_double, 0.0_c_double), rm_stability_exact(1.0_c_double), &
            rm_stability_exact(10.0_c_double), r, detail)
        call require(code /= 0 .and. rm_stability_text(detail%field) == 'e', 'nominal outside range gives an error')
        ! A new function: a bad nominal value and a bad std_dev give an error in the same way.
        code = rm_stability_plate_k_compression(measured(-1.0_c_double, 0.0_c_double), r, r2, detail)
        call require(code /= 0 .and. rm_stability_text(detail%field) == 'alpha', 'two outputs: invalid alpha')
        code = rm_stability_k_braced(measured(1.0_c_double, -1.0_c_double), rm_stability_exact(1.0_c_double), r, detail)
        call require(code /= 0 .and. rm_stability_text(detail%field) == 'std_dev', 'k_braced: bad std_dev')
    end subroutine error_status

end program uncertain
