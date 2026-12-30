! Given plain and measured calls, preserve bits, report warnings and retain errors.
program uncertain
  use ricemath_beams
  use, intrinsic :: ieee_arithmetic
  implicit none
  type(measured) :: span, load_x, section
  type(uncertain_value) :: out
  type(rm_beams_error_detail) :: detail
  type(measured_beam) :: beam
  type(uncertain_at) :: response
  type(measured_f32) :: span4, load4
  type(uncertain_value_f32) :: out4
  real(c_double) :: plain, bad(2,3), corr(2,2), keep
  integer(c_int32_t) :: status
  integer :: j
  span = measured(4.0_c_double, 0.001_c_double)
  load_x = measured(2.0_c_double, 0.002_c_double)
  status = rm_beams_influence_reaction_a(span, load_x, out)
  if (status /= 0 .or. out%std_dev <= 0) error stop 'measured call'
  status = rm_beams_influence_reaction_a(span%value, load_x%value, plain)
  if (status /= 0 .or. transfer(out%value,0_c_int64_t) /= transfer(plain,0_c_int64_t)) error stop 'plain bits'
  span%std_dev = 0
  load_x%std_dev = 0
  status = rm_beams_influence_reaction_a(span, load_x, out)
  if (status /= 0 .or. abs(out%std_dev) > 0) error stop 'exact'
  load_x = measured(0.01_c_double, 0.01_c_double)
  status = rm_beams_influence_reaction_a(span, load_x, out)
  if (status /= 0 .or. mod(out%note,256) /= 1) error stop 'near limit'
  if (index(note_text(out%note),'near_limit') == 0) error stop 'note text'
  section = measured(2.0_c_double, 0.01_c_double)
  load_x = measured(2.0_c_double, 0.0_c_double)
  status = rm_beams_influence_moment(span, section, load_x, out)
  if (status /= 0 .or. mod(out%note,256) /= 1) error stop 'corner'
  keep = out%value
  status = rm_beams_influence_shear(span, section, load_x, out, detail)
  if (mod(status,256) /= 7 .or. transfer(out%value,0_c_int64_t) /= transfer(keep,0_c_int64_t)) error stop 'jump'
  bad = 0
  status = rm_beams_influence_reaction_a(span, load_x, out, detail, bad)
  if (mod(status,256) /= 1 .or. rm_beams_chars(detail%field) /= 'corr') error stop 'shape'
  corr = 1
  corr(1,2) = 2
  status = rm_beams_influence_reaction_a(span, load_x, out, detail, corr)
  if (mod(status,256) /= 1 .or. rm_beams_chars(detail%field) /= 'corr') error stop 'correlation'
  do j=1,3
    select case(j)
    case(1)
      span%std_dev = -1
    case(2)
      span%std_dev = ieee_value(0.0_c_double, ieee_positive_inf)
    case(3)
      span%std_dev = ieee_value(0.0_c_double, ieee_quiet_nan)
    end select
    status = rm_beams_influence_reaction_a(span, load_x, out, detail)
    if (mod(status,256) /= 1 .or. rm_beams_chars(detail%field) /= 'std_dev') error stop 'std_dev'
  end do
  span = measured(-4.0_c_double, 0.0_c_double)
  status = rm_beams_influence_reaction_a(span, load_x, out, detail)
  if (status == 0 .or. rm_beams_chars(detail%field) /= 'span') error stop 'nominal error'
  beam%kind = 0
  beam%args = measured(0.0_c_double,0.0_c_double)
  beam%args(1) = measured(4.0_c_double,0.0_c_double)
  beam%args(2) = measured(2.0_c_double,0.01_c_double)
  beam%args(3) = measured(8.0_c_double,0.0_c_double)
  status = rm_beams_at(beam, measured(2.0_c_double,0.0_c_double), &
    measured(2.0_c_double,0.0_c_double), measured(3.0_c_double,0.0_c_double), response)
  if (status /= 0 .or. mod(response%shear%note,256) /= 2) error stop 'partial jump'
  if (.not. ieee_is_finite(response%moment%value)) error stop 'available moment'
  span4 = measured_f32(4.0_c_float, 0.001_c_float)
  load4 = measured_f32(2.0_c_float, 0.002_c_float)
  status = rm_beams_influence_reaction_a_f32(span4, load4, out4)
  if (status /= 0 .or. out4%std_dev <= 0) error stop 'float32'
  print *, 'Fortran uncertainty edges passed'
end program
