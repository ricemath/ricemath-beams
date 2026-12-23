! Given an existing scalar call and a measured call, both use the same name.
program uncertain
  use ricemath_beams
  implicit none
  type(measured) :: span, load_x
  type(uncertain_value) :: out
  integer(c_int32_t) :: status
  span = measured(4.0_c_double, 0.001_c_double)
  load_x = measured(2.0_c_double, 0.002_c_double)
  status = rm_beams_influence_reaction_a(span, load_x, out)
  if (status /= 0) error stop 'measured call failed'
  if (out%std_dev <= 0) error stop 'missing uncertainty'
end program
