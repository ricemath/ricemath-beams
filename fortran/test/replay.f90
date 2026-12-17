! Replay every row of the repository fixtures through the Fortran binding, in both precisions.
! A value agrees when |y - o| <= k * eps * scale (see the head of the fixture file).
! An error row must give the named kind and input, and must leave the output unchanged.
! Run from the folder fortran/.
program replay
  use, intrinsic :: iso_c_binding
  use ricemath_beams
  implicit none

  character(len=26), parameter :: names(0:16) = [character(len=26) :: &
      'simple_point', 'simple_uniform', 'simple_partial_uniform', 'simple_triangular', &
      'simple_couple', 'simple_end_moments', 'cantilever_point', 'cantilever_uniform', &
      'cantilever_end_couple', 'cantilever_partial_uniform', 'cantilever_triangular', &
      'fixed_point', 'fixed_uniform', 'propped_point', 'propped_uniform', 'overhang_point', &
      'overhang_uniform']
  real(c_double), parameter :: marker = -12345.0_c_double
  integer :: failures

  failures = 0
  call run('../tests/fixtures/beams.tsv', .false.)
  call run('../tests/fixtures/beams_f32.tsv', .true.)
  if (failures > 0) error stop 'replay failed'

contains

  subroutine run(path, single)
    character(len=*), intent(in) :: path
    logical, intent(in) :: single
    character(len=8192) :: line
    character(len=8192) :: field(7)
    integer :: unit, io, rows, errors, n, semi
    real(c_double), allocatable :: c(:), a(:), want(:), scale(:), got(:), k(:)
    real(c_double) :: eps, buffer(64)
    integer(c_int32_t) :: status
    type(rm_beams_error_detail) :: detail

    eps = epsilon(1.0_c_double)
    if (single) eps = real(epsilon(1.0_c_float), c_double)
    rows = 0
    errors = 0
    open (newunit=unit, file=path, status='old', action='read')
    do
      read (unit, '(a)', iostat=io) line
      if (io /= 0) exit
      if (line(1:1) == '#' .or. line(1:8) == 'function') cycle
      call split(line, field)
      semi = index(field(4), ';')
      call numbers(field(4)(1:semi - 1), c)
      call numbers(field(4)(semi + 1:), a)
      ! The f32 file holds float32 inputs written as their exact value.
      buffer = marker
      detail%field = c_null_char
      call evaluate(trim(field(1)), trim(field(2)), single, c, a, buffer, n, status, detail)
      rows = rows + 1
      got = buffer(1:n)
      if (field(5)(1:4) == 'err:') then
        errors = errors + 1
        if (.not. error_matches(trim(field(5)(5:)), status, detail) .or. &
            any(transfer(got, [0_c_int64_t]) /= transfer(marker, 0_c_int64_t))) &
            call fail(path, field, status)
      else if (status /= RM_BEAMS_OK) then
        call fail(path, field, status)
      else
        call numbers(field(5), want)
        call numbers(field(6), scale)
        call numbers(field(7), k)
        if (size(want) /= n .or. size(scale) /= n) then
          call fail(path, field, status)
        else if (any(.not. abs(got) <= huge(got)) .or. &
                 any(scale <= huge(scale) .and. abs(got - want) > k(1) * eps * scale)) then
          call fail(path, field, status)
        end if
      end if
    end do
    close (unit)
    print '(a, a, i0, a, i0, a)', path, ': ', rows, ' rows, ', errors, ' error rows'
    if (rows < 5000 .or. errors == 0) error stop 'too few fixture rows'
  end subroutine run

  subroutine fail(path, field, status)
    character(len=*), intent(in) :: path, field(:)
    integer(c_int32_t), intent(in) :: status

    failures = failures + 1
    if (failures <= 20) print '(8a, i0)', 'FAIL ', path, ' ', trim(field(1)), ' ', &
        trim(field(2)) // ' case ', trim(field(3)), ' status ', status
  end subroutine fail

  logical function error_matches(tag, status, detail)
    character(len=*), intent(in) :: tag
    integer(c_int32_t), intent(in) :: status
    type(rm_beams_error_detail), intent(in) :: detail
    integer :: colon
    character(len=:), allocatable :: kind, name

    colon = index(tag, ':')
    name = ''
    kind = tag
    if (colon > 0) then
      kind = tag(1:colon - 1)
      name = tag(colon + 1:)
    end if
    select case (kind)
    case ('InvalidInput')
      error_matches = rm_beams_error_kind(status) == RM_BEAMS_INVALID_INPUT
    case ('LengthMismatch')
      error_matches = rm_beams_error_kind(status) == RM_BEAMS_LENGTH_MISMATCH
    case ('NoValue')
      error_matches = rm_beams_error_kind(status) == RM_BEAMS_NO_VALUE
    case default
      error_matches = .false.
    end select
    if (name /= '') error_matches = error_matches .and. rm_beams_chars(detail%field) == name
  end function error_matches

  subroutine split(line, field)
    character(len=*), intent(in) :: line
    character(len=*), intent(out) :: field(:)
    integer :: i, first, last

    first = 1
    do i = 1, size(field)
      last = index(line(first:), achar(9))
      if (last == 0) then
        field(i) = line(first:)
        first = len(line)
      else
        field(i) = line(first:first + last - 2)
        first = first + last
      end if
    end do
  end subroutine split

  subroutine numbers(text, v)
    character(len=*), intent(in) :: text
    real(c_double), allocatable, intent(out) :: v(:)
    integer :: i, n

    if (trim(text) == '-') then
      allocate (v(0))
      return
    end if
    n = 1
    do i = 1, len_trim(text)
      if (text(i:i) == ',') n = n + 1
    end do
    allocate (v(n))
    read (text, *) v
  end subroutine numbers

  ! Calls the C function of one fixture row; writes n values to v only on status 0.
  subroutine evaluate(name, what, single, c, a, v, n, status, detail)
    character(len=*), intent(in) :: name, what
    logical, intent(in) :: single
    real(c_double), intent(in) :: c(:), a(:)
    real(c_double), intent(inout) :: v(:)
    integer, intent(out) :: n
    integer(c_int32_t), intent(out) :: status
    type(rm_beams_error_detail), intent(inout) :: detail
    integer :: kind

    do kind = 0, 16
      if (name == names(kind)) then
        call beam_type(kind, what, single, c, a, v, n, status, detail)
        return
      end if
    end do
    select case (name)
    case ('loaded_beam', 'loaded_beam_supports')
      call loaded(name, what, single, c, a, v, n, status, detail)
    case ('continuous_span_ends', 'continuous_at')
      call continuous(name == 'continuous_at', single, c, v, n, status, detail)
    case default
      call plain(name, single, c, v, n, status, detail)
    end select
  end subroutine evaluate

  subroutine beam_type(kind, what, single, c, a, v, n, status, detail)
    integer, intent(in) :: kind
    character(len=*), intent(in) :: what
    logical, intent(in) :: single
    real(c_double), intent(in) :: c(:), a(:)
    real(c_double), intent(inout) :: v(:)
    integer, intent(out) :: n
    integer(c_int32_t), intent(out) :: status
    type(rm_beams_error_detail), intent(inout) :: detail
    type(rm_beams_beam) :: beam
    type(rm_beams_beam_f32) :: beam4
    type(rm_beams_reactions_t) :: r
    type(rm_beams_reactions_f32_t) :: r4
    type(rm_beams_response) :: s
    type(rm_beams_response_f32) :: s4
    type(rm_beams_extremes_t) :: e
    type(rm_beams_extremes_f32_t) :: e4
    real(c_float) :: a4(3)

    beam%kind = int(kind, c_int32_t)
    beam%args = 0
    beam%args(1:size(c)) = c
    beam4%kind = beam%kind
    beam4%args = real(beam%args, c_float)
    a4 = 0
    a4(1:size(a)) = real(a, c_float)
    n = 4
    select case (what)
    case ('new', 'reactions')
      if (single) then
        status = rm_beams_reactions_f32(beam4, r4, detail)
        if (status == 0) v(1:4) = real([r4%force_a, r4%force_b, r4%moment_a, r4%moment_b], c_double)
      else
        status = rm_beams_reactions(beam, r, detail)
        if (status == 0) v(1:4) = [r%force_a, r%force_b, r%moment_a, r%moment_b]
      end if
    case ('at')
      if (single) then
        status = rm_beams_at_f32(beam4, a4(1), a4(2), a4(3), s4, detail)
        if (status == 0) v(1:4) = real([s4%shear, s4%moment, s4%slope, s4%deflection], c_double)
      else
        status = rm_beams_at(beam, a(1), a(2), a(3), s, detail)
        if (status == 0) v(1:4) = [s%shear, s%moment, s%slope, s%deflection]
      end if
    case ('extremes')
      if (single) then
        status = rm_beams_extremes_f32(beam4, a4(1), a4(2), e4, detail)
        if (status == 0) v(1:4) = real([e4%moment_value, e4%moment_x, e4%deflection_value, &
                                        e4%deflection_x], c_double)
      else
        status = rm_beams_extremes(beam, a(1), a(2), e, detail)
        if (status == 0) v(1:4) = [e%moment_value, e%moment_x, e%deflection_value, e%deflection_x]
      end if
    case default
      error stop 'unknown fixture operation'
    end select
  end subroutine beam_type

  ! Row values: [supports,] length, count, then kind and four arguments for each load.
  subroutine loaded(name, what, single, c, a, v, n, status, detail)
    character(len=*), intent(in) :: name, what
    logical, intent(in) :: single
    real(c_double), intent(in) :: c(:), a(:)
    real(c_double), intent(inout) :: v(:)
    integer, intent(out) :: n
    integer(c_int32_t), intent(out) :: status
    type(rm_beams_error_detail), intent(inout) :: detail
    type(rm_beams_load), allocatable, target :: loads(:)
    type(rm_beams_load_f32), allocatable, target :: loads4(:)
    type(rm_beams_loaded_beam) :: beam
    type(rm_beams_loaded_beam_f32) :: beam4
    type(rm_beams_reactions_t) :: r
    type(rm_beams_reactions_f32_t) :: r4
    type(rm_beams_response) :: s
    type(rm_beams_response_f32) :: s4
    type(rm_beams_extremes_t) :: e
    type(rm_beams_extremes_f32_t) :: e4
    real(c_float) :: a4(3)
    integer :: offset, count, i, j

    offset = 0
    beam%supports = RM_BEAMS_SIMPLE_SIMPLE
    if (name == 'loaded_beam_supports') then
      offset = 1
      beam%supports = int(c(1), c_int32_t)
    end if
    count = int(c(offset + 2))
    allocate (loads(count), loads4(count))
    do i = 1, count
      j = offset + 2 + 5 * (i - 1)
      loads(i)%kind = int(c(j + 1), c_int32_t)
      loads(i)%args = c(j + 2:j + 5)
      loads4(i)%kind = loads(i)%kind
      loads4(i)%args = real(loads(i)%args, c_float)
    end do
    beam%length = c(offset + 1)
    beam%count = int(count, c_size_t)
    beam%loads = c_null_ptr
    if (count > 0) beam%loads = c_loc(loads)
    beam4%length = real(beam%length, c_float)
    beam4%supports = beam%supports
    beam4%count = beam%count
    beam4%loads = c_null_ptr
    if (count > 0) beam4%loads = c_loc(loads4)
    a4 = 0
    a4(1:size(a)) = real(a, c_float)
    n = 4
    select case (what)
    case ('new', 'reactions')
      if (single) then
        status = rm_beams_loaded_reactions_f32(beam4, r4, detail)
        if (status == 0) v(1:4) = real([r4%force_a, r4%force_b, r4%moment_a, r4%moment_b], c_double)
      else
        status = rm_beams_loaded_reactions(beam, r, detail)
        if (status == 0) v(1:4) = [r%force_a, r%force_b, r%moment_a, r%moment_b]
      end if
    case ('at')
      if (single) then
        status = rm_beams_loaded_at_f32(beam4, a4(1), a4(2), a4(3), s4, detail)
        if (status == 0) v(1:4) = real([s4%shear, s4%moment, s4%slope, s4%deflection], c_double)
      else
        status = rm_beams_loaded_at(beam, a(1), a(2), a(3), s, detail)
        if (status == 0) v(1:4) = [s%shear, s%moment, s%slope, s%deflection]
      end if
    case ('extremes')
      if (single) then
        status = rm_beams_loaded_extremes_f32(beam4, a4(1), a4(2), e4, detail)
        if (status == 0) v(1:4) = real([e4%moment_value, e4%moment_x, e4%deflection_value, &
                                        e4%deflection_x], c_double)
      else
        status = rm_beams_loaded_extremes(beam, a(1), a(2), e, detail)
        if (status == 0) v(1:4) = [e%moment_value, e%moment_x, e%deflection_value, e%deflection_x]
      end if
    case default
      error stop 'unknown fixture operation'
    end select
  end subroutine loaded

  ! Row values: n, then length, w, p, a for each span; continuous_at adds span, x, e, i.
  subroutine continuous(at, single, c, v, n, status, detail)
    logical, intent(in) :: at, single
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(inout) :: v(:)
    integer, intent(out) :: n
    integer(c_int32_t), intent(out) :: status
    type(rm_beams_error_detail), intent(inout) :: detail
    type(rm_beams_span_load), allocatable :: spans(:)
    type(rm_beams_span_load_f32), allocatable :: spans4(:)
    type(rm_beams_span_ends), allocatable :: ends(:)
    type(rm_beams_span_ends_f32), allocatable :: ends4(:)
    type(rm_beams_response) :: s
    type(rm_beams_response_f32) :: s4
    integer(c_size_t) :: count, span
    integer :: i, j, m

    m = int(c(1))
    count = int(m, c_size_t)
    allocate (spans(m), spans4(m), ends(max(m, 1)), ends4(max(m, 1)))
    do i = 1, m
      j = 1 + 4 * (i - 1)
      spans(i) = rm_beams_span_load(c(j + 1), c(j + 2), c(j + 3), c(j + 4))
      spans4(i) = rm_beams_span_load_f32(real(c(j + 1), c_float), real(c(j + 2), c_float), &
                                         real(c(j + 3), c_float), real(c(j + 4), c_float))
    end do
    j = 1 + 4 * m
    if (at) then
      n = 4
      span = int(c(j + 1), c_size_t)
      if (single) then
        status = rm_beams_continuous_at_f32(spans4, count, span, real(c(j + 2), c_float), &
            real(c(j + 3), c_float), real(c(j + 4), c_float), s4, detail)
        if (status == 0) v(1:4) = real([s4%shear, s4%moment, s4%slope, s4%deflection], c_double)
      else
        status = rm_beams_continuous_at(spans, count, span, c(j + 2), c(j + 3), c(j + 4), s, detail)
        if (status == 0) v(1:4) = [s%shear, s%moment, s%slope, s%deflection]
      end if
    else
      n = 4 * max(m, 1)
      if (single) then
        status = rm_beams_continuous_span_ends_f32(spans4, count, ends4, detail)
        if (status == 0) v(1:n) = [(real([ends4(i)%moment_left, ends4(i)%moment_right, &
            ends4(i)%shear_left, ends4(i)%shear_right], c_double), i=1, m)]
      else
        status = rm_beams_continuous_span_ends(spans, count, ends, detail)
        if (status == 0) v(1:n) = [([ends(i)%moment_left, ends(i)%moment_right, &
            ends(i)%shear_left, ends(i)%shear_right], i=1, m)]
      end if
    end if
  end subroutine continuous

  ! Influence lines and moving loads.
  subroutine plain(name, single, c, v, n, status, detail)
    character(len=*), intent(in) :: name
    logical, intent(in) :: single
    real(c_double), intent(in) :: c(:)
    real(c_double), intent(inout) :: v(:)
    integer, intent(out) :: n
    integer(c_int32_t), intent(out) :: status
    type(rm_beams_error_detail), intent(inout) :: detail
    real(c_double) :: y
    real(c_float), allocatable :: f(:)
    real(c_float) :: y4
    type(rm_beams_moving_moment) :: m
    type(rm_beams_moving_moment_f32) :: m4
    integer(c_size_t) :: na, ns
    integer :: o, p, q

    f = real(c, c_float)
    n = 1
    select case (name)
    case ('influence_reaction_a')
      if (single) then
        status = rm_beams_influence_reaction_a_f32(f(1), f(2), y4, detail)
      else
        status = rm_beams_influence_reaction_a(c(1), c(2), y, detail)
      end if
    case ('influence_reaction_b')
      if (single) then
        status = rm_beams_influence_reaction_b_f32(f(1), f(2), y4, detail)
      else
        status = rm_beams_influence_reaction_b(c(1), c(2), y, detail)
      end if
    case ('influence_shear')
      if (single) then
        status = rm_beams_influence_shear_f32(f(1), f(2), f(3), y4, detail)
      else
        status = rm_beams_influence_shear(c(1), c(2), c(3), y, detail)
      end if
    case ('influence_moment')
      if (single) then
        status = rm_beams_influence_moment_f32(f(1), f(2), f(3), y4, detail)
      else
        status = rm_beams_influence_moment(c(1), c(2), c(3), y, detail)
      end if
    case ('moving_max_moment_at', 'moving_max_moment')
      n = 3
      o = 1
      if (name == 'moving_max_moment_at') o = 2
      na = int(c(o + 1), c_size_t)
      ns = int(c(o + 2), c_size_t)
      p = o + 3
      q = p + int(na)
      if (name == 'moving_max_moment_at') then
        if (single) then
          status = rm_beams_moving_max_moment_at_f32(f(1), f(2), f(p:), na, f(q:), ns, m4, detail)
        else
          status = rm_beams_moving_max_moment_at(c(1), c(2), c(p:), na, c(q:), ns, m, detail)
        end if
      else
        if (single) then
          status = rm_beams_moving_max_moment_f32(f(1), f(p:), na, f(q:), ns, m4, detail)
        else
          status = rm_beams_moving_max_moment(c(1), c(p:), na, c(q:), ns, m, detail)
        end if
      end if
      if (status == 0 .and. single) v(1:3) = real([m4%value, m4%section, m4%front], c_double)
      if (status == 0 .and. .not. single) v(1:3) = [m%value, m%section, m%front]
      return
    case default
      error stop 'unknown fixture function'
    end select
    if (status == 0) then
      if (single) then
        v(1) = real(y4, c_double)
      else
        v(1) = y
      end if
    end if
  end subroutine plain

end program replay
