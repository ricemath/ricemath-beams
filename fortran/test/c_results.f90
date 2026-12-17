! Functions without fixture rows agree with C; rejected input gives a status and does not stop.
program c_results
  use, intrinsic :: iso_c_binding
  use ricemath_beams
  implicit none

  interface
    integer(c_int32_t) function ref_influence_deflection(out) bind(c)
      import
      real(c_double), intent(out) :: out
    end function
    integer(c_int32_t) function ref_influence_slope(out) bind(c)
      import
      real(c_double), intent(out) :: out
    end function
    integer(c_int32_t) function ref_continuous_extremes(out) bind(c)
      import
      type(rm_beams_extremes_t), intent(out) :: out(*)
    end function
    integer(c_int32_t) function ref_search_extremes(out) bind(c)
      import
      type(rm_beams_extremes_t), intent(out) :: out
    end function
    integer(c_int32_t) function ref_stiffness(solution, response) bind(c)
      import
      type(rm_beams_span_solution), intent(out) :: solution(*)
      type(rm_beams_response), intent(out) :: response
    end function
    subroutine ref_sizes(out) bind(c)
      import
      integer(c_size_t), intent(out) :: out(*)
    end subroutine
  end interface

  call sizes()
  call influence()
  call extremes()
  call stiffness()
  call rejected()
  print '(a)', 'c_results: passed'

contains

  subroutine check(ok, what)
    logical, intent(in) :: ok
    character(len=*), intent(in) :: what

    if (ok) return
    print '(2a)', 'FAIL ', what
    error stop 1
  end subroutine

  ! Bit equality of two arrays of doubles.
  logical function same(x, y)
    real(c_double), intent(in) :: x(:), y(:)

    same = all(transfer(x, [0_c_int64_t]) == transfer(y, [0_c_int64_t]))
  end function

  subroutine sizes()
    integer(c_size_t) :: want(10), got(10)
    type(rm_beams_error_detail) :: d
    type(rm_beams_beam) :: b
    type(rm_beams_beam_f32) :: b4
    type(rm_beams_load) :: l
    type(rm_beams_load_f32) :: l4
    type(rm_beams_loaded_beam) :: lb
    type(rm_beams_loaded_beam_f32) :: lb4
    type(rm_beams_stiffness_span) :: s
    type(rm_beams_stiffness_span_f32) :: s4
    type(rm_beams_span_load) :: p

    call ref_sizes(want)
    got = [c_sizeof(d), c_sizeof(b), c_sizeof(b4), c_sizeof(l), c_sizeof(l4), c_sizeof(lb), &
           c_sizeof(lb4), c_sizeof(s), c_sizeof(s4), c_sizeof(p)]
    call check(all(want == got), 'record sizes')
  end subroutine

  subroutine influence()
    real(c_double) :: x(1), y(1)
    real(c_float) :: z

    call check(ref_influence_deflection(x(1)) == 0, 'C deflection')
    call check(rm_beams_influence_deflection(10.0_c_double, 4.0_c_double, 3.0_c_double, &
        200.0_c_double, 3.0_c_double, y(1)) == 0, 'influence_deflection')
    call check(same(x, y), 'influence_deflection value')
    call check(rm_beams_influence_deflection_f32(10.0, 4.0, 3.0, 200.0, 3.0, z) == 0, 'deflection f32')
    call check(abs(z - x(1)) <= 1.0e-5_c_double * abs(x(1)), 'deflection f32 value')
    call check(ref_influence_slope(x(1)) == 0, 'C slope')
    call check(rm_beams_influence_slope(10.0_c_double, 4.0_c_double, 3.0_c_double, &
        200.0_c_double, 3.0_c_double, y(1)) == 0, 'influence_slope')
    call check(same(x, y), 'influence_slope value')
    call check(rm_beams_influence_slope_f32(10.0, 4.0, 3.0, 200.0, 3.0, z) == 0, 'slope f32')
    call check(abs(z - x(1)) <= 1.0e-5_c_double * abs(x(1)), 'slope f32 value')
  end subroutine

  function values(e) result(v)
    type(rm_beams_extremes_t), intent(in) :: e
    real(c_double) :: v(4)

    v = [e%moment_value, e%moment_x, e%deflection_value, e%deflection_x]
  end function

  subroutine extremes()
    type(rm_beams_extremes_t) :: want(2), got(2)
    type(rm_beams_extremes_f32_t) :: got4(2)
    type(rm_beams_span_load) :: spans(2)
    type(rm_beams_span_load_f32) :: spans4(2)
    type(rm_beams_beam) :: beam
    type(rm_beams_beam_f32) :: beam4
    integer :: i

    spans = [rm_beams_span_load(4, 3, 0, 0), rm_beams_span_load(5, 2, 7, 1.5_c_double)]
    spans4 = [rm_beams_span_load_f32(4, 3, 0, 0), rm_beams_span_load_f32(5, 2, 7, 1.5)]
    call check(ref_continuous_extremes(want) == 0, 'C continuous_extremes')
    call check(rm_beams_continuous_extremes(spans, 2_c_size_t, 200.0_c_double, 3.0_c_double, &
        got) == 0, 'continuous_extremes')
    do i = 1, 2
      call check(same(values(want(i)), values(got(i))), 'continuous_extremes value')
    end do
    call check(rm_beams_continuous_extremes_f32(spans4, 2_c_size_t, 200.0, 3.0, got4) == 0, &
        'continuous_extremes f32')
    call check(abs(got4(1)%moment_value - want(1)%moment_value) <= 1.0e-4_c_double * &
        abs(want(1)%moment_value), 'continuous_extremes f32 value')

    beam = rm_beams_beam(RM_BEAMS_SIMPLE_COUPLE, [real(c_double) :: 8, 3, 5, 0])
    beam4 = rm_beams_beam_f32(RM_BEAMS_SIMPLE_COUPLE, [real(c_float) :: 8, 3, 5, 0])
    call check(ref_search_extremes(want(1)) == 0, 'C search_extremes')
    call check(rm_beams_search_extremes(beam, 200.0_c_double, 3.0_c_double, [3.0_c_double], &
        1_c_size_t, got(1)) == 0, 'search_extremes')
    call check(same(values(want(1)), values(got(1))), 'search_extremes value')
    call check(rm_beams_search_extremes_f32(beam4, 200.0, 3.0, [3.0_c_float], 1_c_size_t, &
        got4(1)) == 0, 'search_extremes f32')
    call check(abs(got4(1)%moment_value - want(1)%moment_value) <= 1.0e-4_c_double * &
        abs(want(1)%moment_value), 'search_extremes f32 value')
  end subroutine

  subroutine stiffness()
    type(rm_beams_load), target :: load(1)
    type(rm_beams_load_f32), target :: load4(1)
    type(rm_beams_stiffness_span) :: spans(2)
    type(rm_beams_stiffness_span_f32) :: spans4(2)
    type(rm_beams_span_solution) :: want(2), got(2)
    type(rm_beams_span_solution_f32) :: got4(2)
    type(rm_beams_response) :: at_want, at_got
    type(rm_beams_response_f32) :: at4
    integer(c_int32_t) :: supports(3)
    integer :: i

    load(1) = rm_beams_load(RM_BEAMS_LOAD_POINT, [real(c_double) :: 2, 10, 0, 0])
    load4(1) = rm_beams_load_f32(RM_BEAMS_LOAD_POINT, [real(c_float) :: 2, 10, 0, 0])
    spans(1) = rm_beams_stiffness_span(4, 200, 3, c_loc(load), 1)
    spans(2) = rm_beams_stiffness_span(5, 200, 2, c_loc(load), 1)
    spans4(1) = rm_beams_stiffness_span_f32(4, 200, 3, c_loc(load4), 1)
    spans4(2) = rm_beams_stiffness_span_f32(5, 200, 2, c_loc(load4), 1)
    supports = [RM_BEAMS_NODE_FIXED, RM_BEAMS_NODE_PINNED, RM_BEAMS_NODE_PINNED]
    call check(ref_stiffness(want, at_want) == 0, 'C stiffness')
    call check(rm_beams_stiffness_solve(spans, 2_c_size_t, supports, 3_c_size_t, got) == 0, 'solve')
    do i = 1, 2
      call check(same(transfer(want(i), [0.0_c_double]), transfer(got(i), [0.0_c_double])), &
          'stiffness_solve value')
    end do
    call check(rm_beams_stiffness_at(spans, 2_c_size_t, supports, 3_c_size_t, 1_c_size_t, &
        2.5_c_double, at_got) == 0, 'stiffness_at')
    call check(same(transfer(at_want, [0.0_c_double]), transfer(at_got, [0.0_c_double])), &
        'stiffness_at value')
    call check(rm_beams_stiffness_solve_f32(spans4, 2_c_size_t, supports, 3_c_size_t, got4) == 0, &
        'solve f32')
    call check(abs(got4(1)%force_a - want(1)%force_a) <= 1.0e-4_c_double * abs(want(1)%force_a), &
        'solve f32 value')
    call check(rm_beams_stiffness_at_f32(spans4, 2_c_size_t, supports, 3_c_size_t, 1_c_size_t, &
        2.5, at4) == 0, 'stiffness_at f32')
    call check(abs(at4%moment - at_want%moment) <= 1.0e-4_c_double * abs(at_want%moment), &
        'stiffness_at f32 value')
  end subroutine

  subroutine rejected()
    type(rm_beams_error_detail) :: detail
    type(rm_beams_beam) :: beam
    type(rm_beams_reactions_t) :: r
    real(c_double) :: y
    integer(c_int32_t) :: status

    y = 7
    status = rm_beams_influence_reaction_a(10.0_c_double, 12.0_c_double, y, detail)
    call check(rm_beams_error_kind(status) == RM_BEAMS_INVALID_INPUT, 'rejected status')
    call check(rm_beams_text(rm_beams_error_kind_name(status)) == 'invalid_input', 'kind name')
    call check(rm_beams_chars(detail%field) == 'load_x', 'detail field')
    call check(rm_beams_chars(detail%reason) /= '', 'detail reason')
    call check(transfer(y, 0_c_int64_t) == transfer(7.0_c_double, 0_c_int64_t), 'output unchanged')
    ! A call without the detail record, and a kind that does not exist.
    call check(rm_beams_influence_reaction_a(10.0_c_double, 12.0_c_double, y) == status, 'no detail')
    beam = rm_beams_beam(99_c_int32_t, [real(c_double) :: 0, 0, 0, 0])
    call check(rm_beams_reactions(beam, r) /= RM_BEAMS_OK, 'unknown beam kind')
    call check(rm_beams_text(rm_beams_status_name(RM_BEAMS_NO_VALUE)) == 'no_value', 'status name')
    call check(rm_beams_text(rm_beams_kind_name(RM_BEAMS_SIMPLE_POINT)) /= '', 'beam kind name')
    call check(rm_beams_text(rm_beams_version()) == '0.1.2', 'version')
  end subroutine
end program c_results
