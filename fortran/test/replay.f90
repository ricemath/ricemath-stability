!> Replay the reference cases of the repository through the Fortran binding.
!! fpm runs tests in the folder fortran/, so the files are one level up.
program replay
    use, intrinsic :: iso_c_binding, only: c_double, c_float, c_int32_t
    use ricemath_stability
    use dispatch, only: call_by_name, names
    implicit none

    character(len=*), parameter :: groups(12) = [character(len=32) :: &
        'fixtures/cases', 'data/alignment_inverse', 'data/beamcolumn_deflection', &
        'data/beamcolumn_fixed', 'data/foundation', 'data/ltb_mono', 'data/plate_clamped', &
        'data/plate_free', 'data/secant_unequal', 'data/stepped_column', 'data/tangent_modulus', &
        'fixtures/cases']
    logical :: seen(size(names)) = .false.
    integer :: g, rows, failures, n

    rows = 0
    failures = 0
    do g = 1, size(groups) - 1
        call replay_file('../tests/' // trim(groups(g)) // '.tsv', .false.)
        call replay_file('../tests/' // trim(groups(g)) // '_f32.tsv', .true.)
    end do
    do n = 1, size(names)
        if (.not. seen(n)) then
            print '(2a)', 'no case of ', trim(names(n))
            failures = failures + 1
        end if
    end do
    print '(a,i0,a,i0,a)', 'replay: ', rows, ' rows, ', failures, ' failures'
    if (failures > 0 .or. rows == 0) error stop 1

contains

    subroutine replay_file(path, single)
        character(len=*), intent(in) :: path
        logical, intent(in) :: single
        character(len=1024) :: line
        character(len=256) :: column(10)
        integer :: unit, status

        open (newunit=unit, file=path, status='old', action='read')
        do
            read (unit, '(a)', iostat=status) line
            if (status /= 0) exit
            if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
            call split(line, column)
            call replay_row(column, single)
        end do
        close (unit)
    end subroutine replay_file

    subroutine split(line, column)
        character(len=*), intent(in) :: line
        character(len=*), intent(out) :: column(:)
        integer :: i, from, tab

        from = 1
        do i = 1, size(column)
            tab = index(line(from:), achar(9))
            if (tab == 0) then
                column(i) = line(from:)
                from = len(line)
            else
                column(i) = line(from:from + tab - 2)
                from = from + tab
            end if
        end do
    end subroutine split

    subroutine replay_row(column, single)
        character(len=*), intent(in) :: column(:)
        logical, intent(in) :: single
        character(len=64) :: name
        real(c_double) :: a(16), o64(2), y, o, scale, k, x, bound
        real(c_float) :: o32(2)
        integer(c_int32_t) :: code
        type(rm_stability_error_detail) :: detail
        integer :: n, i, at
        logical :: known, ok

        name = column(1)
        if (single) name = trim(name) // '_f32'
        n = 1
        do i = 1, len_trim(column(4))
            if (column(4)(i:i) == ',') n = n + 1
        end do
        read (column(4), *) a(1:n)
        read (column(5), *) at
        o64 = -7
        o32 = -7
        call call_by_name(trim(name), a, n, o64, o32, code, detail, known)
        rows = rows + 1
        if (.not. known) then
            ok = .false.
        else
            where (names == name) seen = .true.
            if (column(6) /= '-') then
                ok = error_matches(trim(column(6)), code, detail) &
                    .and. all(o64 == -7) .and. all(o32 == -7)
            else
                read (column(7), *) o
                read (column(8), *) scale
                read (column(9), *) k
                y = o64(at + 1)
                bound = k * epsilon(1.0_c_double) * scale
                if (single) then
                    y = o32(at + 1)
                    bound = k * epsilon(1.0_c_float) * scale
                end if
                ok = code == RM_STABILITY_OK .and. abs(y - o) <= bound
                if (column(10) /= '-') then
                    read (column(10), *) x
                    ok = ok .and. abs(y - x) <= bound + abs(x - o)
                end if
            end if
        end if
        if (.not. ok) then
            failures = failures + 1
            print '(7a,i0)', 'failed: ', trim(name), ' ', trim(column(3)), ' ', trim(column(4)), &
                ' code ', code
        end if
    end subroutine replay_row

    logical function error_matches(want, code, detail)
        character(len=*), intent(in) :: want
        integer(c_int32_t), intent(in) :: code
        type(rm_stability_error_detail), intent(in) :: detail
        integer(c_int32_t) :: kind

        kind = rm_stability_error_kind(code)
        if (index(want, 'InvalidInput:') == 1) then
            error_matches = kind == RM_STABILITY_INVALID_INPUT &
                .and. rm_stability_text(detail%field) == want(14:)
        else if (want == 'NotFinite') then
            error_matches = kind == RM_STABILITY_NOT_FINITE
        else
            error_matches = want == 'NotConverged' .and. kind == RM_STABILITY_NOT_CONVERGED
        end if
    end function error_matches

end program replay
