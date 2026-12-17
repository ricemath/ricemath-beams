! A 6 m beam on two supports with an even load of 10 kN/m.
program beam_example
  use, intrinsic :: iso_c_binding
  use ricemath_beams
  implicit none
  type(rm_beams_beam) :: beam
  type(rm_beams_extremes_t) :: peak
  type(rm_beams_error_detail) :: detail
  real(c_double) :: force
  integer(c_int32_t) :: status

  beam = rm_beams_beam(RM_BEAMS_SIMPLE_UNIFORM, [6.0_c_double, 10.0_c_double, 0.0_c_double, &
                                                 0.0_c_double])
  status = rm_beams_extremes(beam, 210.0e6_c_double, 8.0e-5_c_double, peak, detail)
  if (status /= RM_BEAMS_OK) error stop 'extremes failed'
  print '(a, f0.1, a, f0.1, a)', 'moment ', peak%moment_value, ' kN m at ', peak%moment_x, ' m'
  print '(a, f8.5, a, f0.1, a)', 'deflection ', peak%deflection_value, ' m at ', &
      peak%deflection_x, ' m'

  ! The position 12 is outside the span of 10.
  status = rm_beams_influence_reaction_a(10.0_c_double, 12.0_c_double, force, detail)
  if (status /= RM_BEAMS_OK) then
    print '(5a)', 'error: ', rm_beams_text(rm_beams_error_kind_name(status)), ': ', &
        rm_beams_chars(detail%field), ': ' // rm_beams_chars(detail%reason)
  end if
end program beam_example
