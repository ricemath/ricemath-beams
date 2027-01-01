! Fortran binding of the C library of ricemath-beams (header capi/include/ricemath_beams.h).
! The names, the argument order and the status codes are those of the C header.
module ricemath_beams
  use, intrinsic :: iso_c_binding
  implicit none
  public

  integer(c_int32_t), parameter :: RM_BEAMS_OK = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_INVALID_INPUT = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_LENGTH_MISMATCH = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_NO_VALUE = 3_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_NULL_POINTER = 4_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_PANIC = 5_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_UNKNOWN_ERROR = 6_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_DETAIL_EXPECTED = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_DETAIL_FOUND = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_DETAIL_INDEX = 4_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_DETAIL_EXPECTED_VALUE = 8_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_DETAIL_FOUND_VALUE = 16_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_SIMPLE_POINT = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_SIMPLE_UNIFORM = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_SIMPLE_PARTIAL_UNIFORM = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_SIMPLE_TRIANGULAR = 3_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_SIMPLE_COUPLE = 4_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_SIMPLE_END_MOMENTS = 5_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_CANTILEVER_POINT = 6_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_CANTILEVER_UNIFORM = 7_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_CANTILEVER_END_COUPLE = 8_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_CANTILEVER_PARTIAL_UNIFORM = 9_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_CANTILEVER_TRIANGULAR = 10_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_FIXED_POINT = 11_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_FIXED_UNIFORM = 12_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_PROPPED_POINT = 13_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_PROPPED_UNIFORM = 14_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_OVERHANG_POINT = 15_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_OVERHANG_UNIFORM = 16_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_LOAD_POINT = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_LOAD_COUPLE = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_LOAD_DISTRIBUTED = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_SIMPLE_SIMPLE = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_FIXED_FREE = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_FIXED_FIXED = 2_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_FIXED_SIMPLE = 3_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_NODE_FREE = 0_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_NODE_PINNED = 1_c_int32_t
  integer(c_int32_t), parameter :: RM_BEAMS_NODE_FIXED = 2_c_int32_t

  type, bind(c) :: rm_beams_error_detail
    integer(c_int32_t) :: code
    integer(c_int32_t) :: set
    integer(c_int64_t) :: expected, found, index
    real(c_double) :: expected_value, found_value
    character(kind=c_char) :: field(32)
    character(kind=c_char) :: reason(128)
  end type rm_beams_error_detail

  ! Whole-beam result: read span_ratio only when has_span_ratio is nonzero.
  type, bind(c) :: rm_beams_beam_check_t
    real(c_double) :: force_a, force_b, moment_a, moment_b, largest_shear
    real(c_double) :: moment_value, moment_x, deflection_value, deflection_x, stress, span_ratio
    integer(c_int32_t) :: has_span_ratio
  end type rm_beams_beam_check_t

  type, bind(c) :: rm_beams_beam
    integer(c_int32_t) :: kind
    real(c_double) :: args(4)
  end type rm_beams_beam

  type, bind(c) :: rm_beams_beam_f32
    integer(c_int32_t) :: kind
    real(c_float) :: args(4)
  end type rm_beams_beam_f32

  type, bind(c) :: rm_beams_reactions_t
    real(c_double) :: force_a, force_b, moment_a, moment_b
  end type rm_beams_reactions_t

  type, bind(c) :: rm_beams_reactions_f32_t
    real(c_float) :: force_a, force_b, moment_a, moment_b
  end type rm_beams_reactions_f32_t

  type, bind(c) :: rm_beams_response
    real(c_double) :: shear, moment, slope, deflection
  end type rm_beams_response

  type, bind(c) :: rm_beams_response_f32
    real(c_float) :: shear, moment, slope, deflection
  end type rm_beams_response_f32

  type, bind(c) :: rm_beams_extremes_t
    real(c_double) :: moment_value, moment_x, deflection_value, deflection_x
  end type rm_beams_extremes_t

  type, bind(c) :: rm_beams_extremes_f32_t
    real(c_float) :: moment_value, moment_x, deflection_value, deflection_x
  end type rm_beams_extremes_f32_t

  type, bind(c) :: rm_beams_load
    integer(c_int32_t) :: kind
    real(c_double) :: args(4)
  end type rm_beams_load

  type, bind(c) :: rm_beams_load_f32
    integer(c_int32_t) :: kind
    real(c_float) :: args(4)
  end type rm_beams_load_f32

  type, bind(c) :: rm_beams_loaded_beam
    real(c_double) :: length
    integer(c_int32_t) :: supports
    type(c_ptr) :: loads
    integer(c_size_t) :: count
  end type rm_beams_loaded_beam

  type, bind(c) :: rm_beams_loaded_beam_f32
    real(c_float) :: length
    integer(c_int32_t) :: supports
    type(c_ptr) :: loads
    integer(c_size_t) :: count
  end type rm_beams_loaded_beam_f32

  type, bind(c) :: rm_beams_moving_moment
    real(c_double) :: value, section, front
  end type rm_beams_moving_moment

  type, bind(c) :: rm_beams_moving_moment_f32
    real(c_float) :: value, section, front
  end type rm_beams_moving_moment_f32

  type, bind(c) :: rm_beams_span_load
    real(c_double) :: length, w, p, a
  end type rm_beams_span_load

  type, bind(c) :: rm_beams_span_load_f32
    real(c_float) :: length, w, p, a
  end type rm_beams_span_load_f32

  type, bind(c) :: rm_beams_span_ends
    real(c_double) :: moment_left, moment_right, shear_left, shear_right
  end type rm_beams_span_ends

  type, bind(c) :: rm_beams_span_ends_f32
    real(c_float) :: moment_left, moment_right, shear_left, shear_right
  end type rm_beams_span_ends_f32

  type, bind(c) :: rm_beams_stiffness_span
    real(c_double) :: length, e, i
    type(c_ptr) :: loads
    integer(c_size_t) :: count
  end type rm_beams_stiffness_span

  type, bind(c) :: rm_beams_stiffness_span_f32
    real(c_float) :: length, e, i
    type(c_ptr) :: loads
    integer(c_size_t) :: count
  end type rm_beams_stiffness_span_f32

  type, bind(c) :: rm_beams_span_solution
    real(c_double) :: force_a, force_b, moment_a, moment_b, deflection_a, slope_a, deflection_b, slope_b
  end type rm_beams_span_solution

  type, bind(c) :: rm_beams_span_solution_f32
    real(c_float) :: force_a, force_b, moment_a, moment_b, deflection_a, slope_a, deflection_b, slope_b
  end type rm_beams_span_solution_f32

  include 'uncertain_declarations.inc'

  interface
    function rm_beams_reactions_plain(beam, out, detail) bind(c, name="rm_beams_reactions") result(res)
      import :: c_int32_t, rm_beams_beam, rm_beams_error_detail, rm_beams_reactions_t
      type(rm_beams_beam), intent(in) :: beam
      type(rm_beams_reactions_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_reactions_plain
    function rm_beams_at_plain(beam, x, e, i, out, detail) bind(c, name="rm_beams_at") result(res)
      import :: c_double, c_int32_t, rm_beams_beam, rm_beams_error_detail, rm_beams_response
      type(rm_beams_beam), intent(in) :: beam
      real(c_double), value :: x
      real(c_double), value :: e
      real(c_double), value :: i
      type(rm_beams_response), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_at_plain
    function rm_beams_extremes_plain(beam, e, i, out, detail) &
        bind(c, name="rm_beams_extremes") result(res)
      import :: c_double, c_int32_t, rm_beams_beam, rm_beams_error_detail, rm_beams_extremes_t
      type(rm_beams_beam), intent(in) :: beam
      real(c_double), value :: e
      real(c_double), value :: i
      type(rm_beams_extremes_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_extremes_plain
    function rm_beams_search_extremes(beam, e, i, couples, count, out, detail) &
        bind(c, name="rm_beams_search_extremes") result(res)
      import
      type(rm_beams_beam), intent(in) :: beam
      real(c_double), value :: e
      real(c_double), value :: i
      real(c_double), intent(in) :: couples(*)
      integer(c_size_t), value :: count
      type(rm_beams_extremes_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_search_extremes
    function rm_beams_reactions_f32_plain(beam, out, detail) &
        bind(c, name="rm_beams_reactions_f32") result(res)
      import :: c_int32_t, rm_beams_beam_f32, rm_beams_error_detail, rm_beams_reactions_f32_t
      type(rm_beams_beam_f32), intent(in) :: beam
      type(rm_beams_reactions_f32_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_reactions_f32_plain
    function rm_beams_at_f32_plain(beam, x, e, i, out, detail) bind(c, name="rm_beams_at_f32") result(res)
      import :: c_float, c_int32_t, rm_beams_beam_f32, rm_beams_error_detail, rm_beams_response_f32
      type(rm_beams_beam_f32), intent(in) :: beam
      real(c_float), value :: x
      real(c_float), value :: e
      real(c_float), value :: i
      type(rm_beams_response_f32), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_at_f32_plain
    function rm_beams_extremes_f32_plain(beam, e, i, out, detail) &
        bind(c, name="rm_beams_extremes_f32") result(res)
      import
      type(rm_beams_beam_f32), intent(in) :: beam
      real(c_float), value :: e
      real(c_float), value :: i
      type(rm_beams_extremes_f32_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_extremes_f32_plain
    function rm_beams_search_extremes_f32(beam, e, i, couples, count, out, detail) &
        bind(c, name="rm_beams_search_extremes_f32") result(res)
      import
      type(rm_beams_beam_f32), intent(in) :: beam
      real(c_float), value :: e
      real(c_float), value :: i
      real(c_float), intent(in) :: couples(*)
      integer(c_size_t), value :: count
      type(rm_beams_extremes_f32_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_search_extremes_f32
    function rm_beams_loaded_reactions(beam, out, detail) &
        bind(c, name="rm_beams_loaded_reactions") result(res)
      import :: c_int32_t, rm_beams_error_detail, rm_beams_loaded_beam, rm_beams_reactions_t
      type(rm_beams_loaded_beam), intent(in) :: beam
      type(rm_beams_reactions_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_loaded_reactions
    function rm_beams_loaded_at(beam, x, e, i, out, detail) &
        bind(c, name="rm_beams_loaded_at") result(res)
      import :: c_double, c_int32_t, rm_beams_error_detail, rm_beams_loaded_beam, rm_beams_response
      type(rm_beams_loaded_beam), intent(in) :: beam
      real(c_double), value :: x
      real(c_double), value :: e
      real(c_double), value :: i
      type(rm_beams_response), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_loaded_at
    function rm_beams_loaded_extremes(beam, e, i, out, detail) &
        bind(c, name="rm_beams_loaded_extremes") result(res)
      import
      type(rm_beams_loaded_beam), intent(in) :: beam
      real(c_double), value :: e
      real(c_double), value :: i
      type(rm_beams_extremes_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_loaded_extremes
    function rm_beams_loaded_reactions_f32(beam, out, detail) &
        bind(c, name="rm_beams_loaded_reactions_f32") result(res)
      import :: c_int32_t, rm_beams_error_detail, rm_beams_loaded_beam_f32, rm_beams_reactions_f32_t
      type(rm_beams_loaded_beam_f32), intent(in) :: beam
      type(rm_beams_reactions_f32_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_loaded_reactions_f32
    function rm_beams_loaded_at_f32(beam, x, e, i, out, detail) &
        bind(c, name="rm_beams_loaded_at_f32") result(res)
      import
      type(rm_beams_loaded_beam_f32), intent(in) :: beam
      real(c_float), value :: x
      real(c_float), value :: e
      real(c_float), value :: i
      type(rm_beams_response_f32), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_loaded_at_f32
    function rm_beams_loaded_extremes_f32(beam, e, i, out, detail) &
        bind(c, name="rm_beams_loaded_extremes_f32") result(res)
      import
      type(rm_beams_loaded_beam_f32), intent(in) :: beam
      real(c_float), value :: e
      real(c_float), value :: i
      type(rm_beams_extremes_f32_t), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_loaded_extremes_f32
    function rm_beams_influence_reaction_a_plain(span, load_x, out, detail) &
        bind(c, name="rm_beams_influence_reaction_a") result(res)
      import :: c_double, c_int32_t, rm_beams_error_detail
      real(c_double), value :: span
      real(c_double), value :: load_x
      real(c_double), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_reaction_a_plain
    function rm_beams_influence_reaction_b_plain(span, load_x, out, detail) &
        bind(c, name="rm_beams_influence_reaction_b") result(res)
      import :: c_double, c_int32_t, rm_beams_error_detail
      real(c_double), value :: span
      real(c_double), value :: load_x
      real(c_double), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_reaction_b_plain
    function rm_beams_influence_shear_plain(span, section, load_x, out, detail) &
        bind(c, name="rm_beams_influence_shear") result(res)
      import :: c_double, c_int32_t, rm_beams_error_detail
      real(c_double), value :: span
      real(c_double), value :: section
      real(c_double), value :: load_x
      real(c_double), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_shear_plain
    function rm_beams_influence_moment_plain(span, section, load_x, out, detail) &
        bind(c, name="rm_beams_influence_moment") result(res)
      import :: c_double, c_int32_t, rm_beams_error_detail
      real(c_double), value :: span
      real(c_double), value :: section
      real(c_double), value :: load_x
      real(c_double), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_moment_plain
    function rm_beams_influence_reaction_a_f32_plain(span, load_x, out, detail) &
        bind(c, name="rm_beams_influence_reaction_a_f32") result(res)
      import :: c_float, c_int32_t, rm_beams_error_detail
      real(c_float), value :: span
      real(c_float), value :: load_x
      real(c_float), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_reaction_a_f32_plain
    function rm_beams_influence_reaction_b_f32_plain(span, load_x, out, detail) &
        bind(c, name="rm_beams_influence_reaction_b_f32") result(res)
      import :: c_float, c_int32_t, rm_beams_error_detail
      real(c_float), value :: span
      real(c_float), value :: load_x
      real(c_float), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_reaction_b_f32_plain
    function rm_beams_influence_shear_f32_plain(span, section, load_x, out, detail) &
        bind(c, name="rm_beams_influence_shear_f32") result(res)
      import :: c_float, c_int32_t, rm_beams_error_detail
      real(c_float), value :: span
      real(c_float), value :: section
      real(c_float), value :: load_x
      real(c_float), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_shear_f32_plain
    function rm_beams_influence_moment_f32_plain(span, section, load_x, out, detail) &
        bind(c, name="rm_beams_influence_moment_f32") result(res)
      import :: c_float, c_int32_t, rm_beams_error_detail
      real(c_float), value :: span
      real(c_float), value :: section
      real(c_float), value :: load_x
      real(c_float), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_moment_f32_plain
    function rm_beams_stiffness_solve(spans, n, supports, support_count, out, detail) &
        bind(c, name="rm_beams_stiffness_solve") result(res)
      import
      type(rm_beams_stiffness_span), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(in) :: supports(*)
      integer(c_size_t), value :: support_count
      type(rm_beams_span_solution), intent(inout) :: out(*)
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_stiffness_solve
    function rm_beams_stiffness_at(spans, n, supports, support_count, span, x, out, detail) &
        bind(c, name="rm_beams_stiffness_at") result(res)
      import
      type(rm_beams_stiffness_span), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(in) :: supports(*)
      integer(c_size_t), value :: support_count
      integer(c_size_t), value :: span
      real(c_double), value :: x
      type(rm_beams_response), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_stiffness_at
    function rm_beams_stiffness_solve_f32(spans, n, supports, support_count, out, detail) &
        bind(c, name="rm_beams_stiffness_solve_f32") result(res)
      import
      type(rm_beams_stiffness_span_f32), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(in) :: supports(*)
      integer(c_size_t), value :: support_count
      type(rm_beams_span_solution_f32), intent(inout) :: out(*)
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_stiffness_solve_f32
    function rm_beams_stiffness_at_f32(spans, n, supports, support_count, span, x, out, detail) &
        bind(c, name="rm_beams_stiffness_at_f32") result(res)
      import
      type(rm_beams_stiffness_span_f32), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      integer(c_int32_t), intent(in) :: supports(*)
      integer(c_size_t), value :: support_count
      integer(c_size_t), value :: span
      real(c_float), value :: x
      type(rm_beams_response_f32), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_stiffness_at_f32
    function rm_beams_moving_max_moment_at(span, section, axles, axle_count, spacings, &
        spacing_count, out, detail) &
        bind(c, name="rm_beams_moving_max_moment_at") result(res)
      import :: c_double, c_int32_t, c_size_t, rm_beams_error_detail, rm_beams_moving_moment
      real(c_double), value :: span
      real(c_double), value :: section
      real(c_double), intent(in) :: axles(*)
      integer(c_size_t), value :: axle_count
      real(c_double), intent(in) :: spacings(*)
      integer(c_size_t), value :: spacing_count
      type(rm_beams_moving_moment), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_moving_max_moment_at
    function rm_beams_moving_max_moment(span, axles, axle_count, spacings, spacing_count, out, &
        detail) &
        bind(c, name="rm_beams_moving_max_moment") result(res)
      import :: c_double, c_int32_t, c_size_t, rm_beams_error_detail, rm_beams_moving_moment
      real(c_double), value :: span
      real(c_double), intent(in) :: axles(*)
      integer(c_size_t), value :: axle_count
      real(c_double), intent(in) :: spacings(*)
      integer(c_size_t), value :: spacing_count
      type(rm_beams_moving_moment), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_moving_max_moment
    function rm_beams_moving_max_moment_at_f32(span, section, axles, axle_count, spacings, &
        spacing_count, out, detail) &
        bind(c, name="rm_beams_moving_max_moment_at_f32") result(res)
      import :: c_float, c_int32_t, c_size_t, rm_beams_error_detail, rm_beams_moving_moment_f32
      real(c_float), value :: span
      real(c_float), value :: section
      real(c_float), intent(in) :: axles(*)
      integer(c_size_t), value :: axle_count
      real(c_float), intent(in) :: spacings(*)
      integer(c_size_t), value :: spacing_count
      type(rm_beams_moving_moment_f32), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_moving_max_moment_at_f32
    function rm_beams_moving_max_moment_f32(span, axles, axle_count, spacings, spacing_count, &
        out, detail) &
        bind(c, name="rm_beams_moving_max_moment_f32") result(res)
      import :: c_float, c_int32_t, c_size_t, rm_beams_error_detail, rm_beams_moving_moment_f32
      real(c_float), value :: span
      real(c_float), intent(in) :: axles(*)
      integer(c_size_t), value :: axle_count
      real(c_float), intent(in) :: spacings(*)
      integer(c_size_t), value :: spacing_count
      type(rm_beams_moving_moment_f32), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_moving_max_moment_f32
    function rm_beams_continuous_span_ends(spans, n, out, detail) &
        bind(c, name="rm_beams_continuous_span_ends") result(res)
      import :: c_int32_t, c_size_t, rm_beams_error_detail, rm_beams_span_ends, rm_beams_span_load
      type(rm_beams_span_load), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      type(rm_beams_span_ends), intent(inout) :: out(*)
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_continuous_span_ends
    function rm_beams_continuous_at(spans, n, span, x, e, i, out, detail) &
        bind(c, name="rm_beams_continuous_at") result(res)
      import
      type(rm_beams_span_load), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      integer(c_size_t), value :: span
      real(c_double), value :: x
      real(c_double), value :: e
      real(c_double), value :: i
      type(rm_beams_response), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_continuous_at
    function rm_beams_continuous_span_ends_f32(spans, n, out, detail) &
        bind(c, name="rm_beams_continuous_span_ends_f32") result(res)
      import
      type(rm_beams_span_load_f32), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      type(rm_beams_span_ends_f32), intent(inout) :: out(*)
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_continuous_span_ends_f32
    function rm_beams_continuous_at_f32(spans, n, span, x, e, i, out, detail) &
        bind(c, name="rm_beams_continuous_at_f32") result(res)
      import
      type(rm_beams_span_load_f32), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      integer(c_size_t), value :: span
      real(c_float), value :: x
      real(c_float), value :: e
      real(c_float), value :: i
      type(rm_beams_response_f32), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_continuous_at_f32
    function rm_beams_influence_deflection_plain(span, section, load_x, e, i, out, detail) &
        bind(c, name="rm_beams_influence_deflection") result(res)
      import :: c_double, c_int32_t, rm_beams_error_detail
      real(c_double), value :: span
      real(c_double), value :: section
      real(c_double), value :: load_x
      real(c_double), value :: e
      real(c_double), value :: i
      real(c_double), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_deflection_plain
    function rm_beams_influence_slope_plain(span, section, load_x, e, i, out, detail) &
        bind(c, name="rm_beams_influence_slope") result(res)
      import :: c_double, c_int32_t, rm_beams_error_detail
      real(c_double), value :: span
      real(c_double), value :: section
      real(c_double), value :: load_x
      real(c_double), value :: e
      real(c_double), value :: i
      real(c_double), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_slope_plain
    function rm_beams_continuous_extremes(spans, n, e, i, out, detail) &
        bind(c, name="rm_beams_continuous_extremes") result(res)
      import
      type(rm_beams_span_load), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      real(c_double), value :: e
      real(c_double), value :: i
      type(rm_beams_extremes_t), intent(inout) :: out(*)
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_continuous_extremes
    function rm_beams_influence_deflection_f32_plain(span, section, load_x, e, i, out, detail) &
        bind(c, name="rm_beams_influence_deflection_f32") result(res)
      import :: c_float, c_int32_t, rm_beams_error_detail
      real(c_float), value :: span
      real(c_float), value :: section
      real(c_float), value :: load_x
      real(c_float), value :: e
      real(c_float), value :: i
      real(c_float), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_deflection_f32_plain
    function rm_beams_influence_slope_f32_plain(span, section, load_x, e, i, out, detail) &
        bind(c, name="rm_beams_influence_slope_f32") result(res)
      import :: c_float, c_int32_t, rm_beams_error_detail
      real(c_float), value :: span
      real(c_float), value :: section
      real(c_float), value :: load_x
      real(c_float), value :: e
      real(c_float), value :: i
      real(c_float), intent(inout) :: out
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_influence_slope_f32_plain
    function rm_beams_continuous_extremes_f32(spans, n, e, i, out, detail) &
        bind(c, name="rm_beams_continuous_extremes_f32") result(res)
      import
      type(rm_beams_span_load_f32), intent(in) :: spans(*)
      integer(c_size_t), value :: n
      real(c_float), value :: e
      real(c_float), value :: i
      type(rm_beams_extremes_f32_t), intent(inout) :: out(*)
      type(rm_beams_error_detail), intent(inout), optional :: detail
      integer(c_int32_t) :: res
    end function rm_beams_continuous_extremes_f32
    function rm_beams_error_kind(code) bind(c, name="rm_beams_error_kind") result(res)
      import :: c_int32_t
      integer(c_int32_t), value :: code
      integer(c_int32_t) :: res
    end function rm_beams_error_kind
    function rm_beams_error_kind_name(code) bind(c, name="rm_beams_error_kind_name") result(res)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: code
      type(c_ptr) :: res
    end function rm_beams_error_kind_name
    function rm_beams_status_name(status) bind(c, name="rm_beams_status_name") result(res)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: status
      type(c_ptr) :: res
    end function rm_beams_status_name
    function rm_beams_kind_name(kind) bind(c, name="rm_beams_kind_name") result(res)
      import :: c_int32_t, c_ptr
      integer(c_int32_t), value :: kind
      type(c_ptr) :: res
    end function rm_beams_kind_name
    function rm_beams_beam_check(length, case_kind, a, load, e, i, extreme_fibre, out, detail) &
        bind(c, name="rm_beams_beam_check") result(res)
      import
      real(c_double), value :: length, a, load, e, i, extreme_fibre
      integer(c_int32_t), value :: case_kind
      type(rm_beams_beam_check_t), intent(inout) :: out
      type(rm_beams_error_detail), optional, intent(out) :: detail
      integer(c_int32_t) :: res
    end function rm_beams_beam_check
    function rm_beams_version() bind(c, name="rm_beams_version") result(res)
      import :: c_ptr
      type(c_ptr) :: res
    end function rm_beams_version
  end interface

contains
  include 'uncertain_procedures.inc'

  ! The text of a C string that the library returns, such as rm_beams_version().
  function rm_beams_text(ptr) result(text)
    type(c_ptr), intent(in) :: ptr
    character(len=:), allocatable :: text
    character(kind=c_char), pointer :: chars(:)
    integer :: n

    text = ''
    if (.not. c_associated(ptr)) return
    call c_f_pointer(ptr, chars, [256])
    do n = 1, size(chars)
      if (chars(n) == c_null_char) return
      text = text // chars(n)
    end do
  end function rm_beams_text

  ! The text of a fixed character field of rm_beams_error_detail (field or reason).
  pure function rm_beams_chars(field) result(text)
    character(kind=c_char), intent(in) :: field(:)
    character(len=:), allocatable :: text
    integer :: n

    text = ''
    do n = 1, size(field)
      if (field(n) == c_null_char) return
      text = text // field(n)
    end do
  end function rm_beams_chars

end module ricemath_beams
