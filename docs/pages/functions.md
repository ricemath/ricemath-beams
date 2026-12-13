# ricemath-astro-obs

**Languages:** [Rust](https://github.com/ricemath/ricemath-beams/blob/main/README.md) | [Go](https://github.com/ricemath/ricemath-beams/blob/main/go/README.md) | [Python](https://github.com/ricemath/ricemath-beams/blob/main/python/README.md) | [JavaScript and TypeScript](https://github.com/ricemath/ricemath-beams/blob/main/wasm/js/README.md) | [C](https://github.com/ricemath/ricemath-beams/blob/main/docs/c-api.md) | [R (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#r) | [Perl](https://github.com/ricemath/ricemath-beams/blob/main/docs/perl.md) | [Java (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#java) | [Ada (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#ada) | [Kotlin (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#kotlin) | [Fortran (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#fortran) | [MATLAB and Octave](https://github.com/ricemath/ricemath-beams/blob/main/docs/matlab.md) | [C# and .NET (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#csharp) | [Excel](https://github.com/ricemath/ricemath-beams/blob/main/docs/excel.md) | [PHP (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#php) | [Swift (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#swift) | [Visual Basic (under construction)](https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/under-construction.md#vb)

## In plain words

This library does the sums that an observer of the night sky needs. It answers questions like these: how much of a star's light does the air take away? How long must the camera expose to get a clean picture? How big is one pixel on the sky? Amateur astronomers, students, and people who write software for telescopes use it. For example, you plan to take a picture of a faint galaxy low in the sky. You give the library the angle of the galaxy and the numbers of your camera. It tells you how much light the air takes away and how long you must expose. You can then plan the night before you go outside. Each function takes plain numbers and gives back one number or an error.

## Words to know

- **Zenith:** The point in the sky straight above you.
- **Zenith distance:** The angle between an object and the zenith.
- **Airmass:** The amount of air that light crosses, compared with the amount straight overhead.
- **Magnitude:** A number for the brightness of a star. A lower number means a brighter star.
- **Extinction:** The loss of light in the air.
- **Optical depth:** A number for how opaque the air is.
- **Refraction:** The bend of light in the air.
- **Flux density:** The power of light for each unit of area and each unit of colour.
- **Jansky:** A unit of flux density. 1 jansky is 1e-23 erg per second per square centimetre per hertz.
- **AB and ST magnitude:** Two systems that tie a magnitude to a flux density.
- **Hour angle:** How far an object is west of the north-south line in the sky.
- **Declination:** How far an object is north of the sky equator.
- **Latitude:** How far the observer is north of the Earth equator.
- **Parallactic angle:** The tilt of the up direction of the sky at an object.
- **Plate scale:** The angle of sky for each unit of length on the sensor.
- **Focal length:** The distance from the lens or mirror to the sensor.
- **Signal-to-noise ratio:** The size of the signal divided by the size of the random noise.
- **Read noise:** The random error that the camera adds when it reads a pixel.
- **Dark rate:** The count that the camera makes with no light, from its own heat.
- **Parsec:** A unit of distance. 1 parsec is about 3.26 light years.
- **Radian:** A unit of angle. 1 radian is about 57.3 degrees.
- **InvalidInput:** An error. An input is outside its allowed range.
- **NoValue:** An error. The inputs are valid, but no finite result exists.

## Airmass

Airmass tells you how much air the light of a star crosses, compared with the air above you.

### airmass_plane_parallel

**In plain words:** Tells you how much air a star's light crosses when you treat the air as a flat sheet. Use it for stars that are not near the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. At least 0 and less than pi/2 (about 1.5708).

**Result:** The airmass. It has no unit. It is 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` is not a finite number, is below 0, or is pi/2 or more. Fails with `NoValue` when the result is too large for the number type.

**Method:** It returns 1 divided by the cosine of the zenith angle.

### airmass_spherical

**In plain words:** Tells you how much air a star's light crosses when the air is a round shell of equal density around the planet. Use it when the star is close to the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the height of the air shell. It has no unit. It must be above 0 and at most the largest number of the type divided by 4. Use one length unit for both lengths.

**Result:** The airmass. It has no unit.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It finds the length of a straight line through a round shell of air and divides it by the shell height.

### airmass_exponential

**In plain words:** Tells you how much air a star's light crosses when the air gets thinner with height, as real air does. Use it for the best airmass near the horizon.

**Inputs:**
- `zenith`: angle from straight overhead, in radians. From 0 to pi/2, including pi/2.
- `radius_ratio`: planet radius divided by the scale height (the height over which the air density falls by a factor of e). It has no unit. It must be above 0 and at most the largest number of the type divided by 4.

**Result:** The airmass. It has no unit. It is exactly 1 straight overhead.

**It fails when:** Fails with `InvalidInput` when `zenith` or `radius_ratio` is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It adds up the air density along the ray with a numerical integral.

## Extinction

Extinction is the loss of starlight in the air. It makes stars look fainter than they are.

### observed_magnitude

**In plain words:** Tells you how faint a star looks from the ground, when you know its brightness above the air. Use it to plan an observation.

**Inputs:**
- `magnitude`: brightness above the air, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude seen from the ground, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It adds the coefficient times the airmass to the magnitude.

### extra_atmospheric_magnitude

**In plain words:** Tells you how bright a star is above the air, when you measured it from the ground. Use it to remove the loss of light in the air.

**Inputs:**
- `magnitude`: measured brightness, in magnitudes. Any finite number.
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.
- `airmass`: no unit. Finite and at least 0.

**Result:** The magnitude above the air, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite, or `airmass` is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the coefficient times the airmass from the magnitude.

### transmission

**In plain words:** Tells you what part of the light gets through the air. A result of 0.8 means that 80 percent of the light arrives.

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Finite and at least 0.
- `airmass`: no unit. Finite and at least 0.

**Result:** A number from 0 to 1. It has no unit.

**It fails when:** Fails with `InvalidInput` when `optical_depth` or `airmass` is not finite or is below 0. Fails with `NoValue` when the result is not finite.

**Method:** It returns e raised to minus the optical depth times the airmass.

### extinction_from_optical_depth

**In plain words:** Changes the opaqueness of the air into the extinction in magnitudes. Use it when a source gives you one and you need the other.

**Inputs:**
- `optical_depth`: how opaque the air is. No unit. Any finite number, also below 0.

**Result:** The extinction coefficient, in magnitudes for each unit of airmass.

**It fails when:** Fails with `InvalidInput` when `optical_depth` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the optical depth by 2.5 times the base-10 logarithm of e.

### optical_depth_from_extinction

**In plain words:** Changes the extinction in magnitudes into the opaqueness of the air. It is the reverse of `extinction_from_optical_depth`.

**Inputs:**
- `coefficient`: extinction in magnitudes for each unit of airmass. Any finite number.

**Result:** The optical depth. It has no unit.

**It fails when:** Fails with `InvalidInput` when `coefficient` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies the coefficient by 0.4 times the natural logarithm of 10.

### langley_fit

**In plain words:** Finds how much the air dims starlight, from a set of measurements of one star at different heights in the sky. Use it to find the extinction of a night.

**Inputs:**
- `airmass`: a list of airmass values. No unit. Finite. At least 2 values. They must not all be equal.
- `magnitude`: a list of measured magnitudes, one for each airmass value. Finite. It must have the same length as `airmass`.

**Result:** A `LineFit` with a `slope` (the extinction, in magnitudes for each unit of airmass) and an `intercept` (the magnitude above the air).

**It fails when:** Fails with `InvalidInput` when the lists have different lengths, have fewer than 2 values, or hold a value that is not finite. Fails with `NoValue` when all airmass values are equal or the result is not finite.

**Method:** It fits a straight line to the points with least squares.

## Flux density and magnitude systems

Flux density is the power of light that reaches you for each unit of area and each unit of colour. These functions change it into a magnitude and back.

### ab_magnitude

**In plain words:** Gives the AB magnitude of a source, when you know how much light it sends for each unit of frequency. Use it to compare brightness in the AB system.

**Inputs:**
- `flux_density`: flux density per unit of frequency, in jansky. Finite and above 0.

**Result:** The AB magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts 2.5 times the base-10 logarithm of the flux density from 8.90.

### flux_density_from_ab

**In plain words:** Gives the flux density in jansky of a source, when you know its AB magnitude. It is the reverse of `ab_magnitude`.

**Inputs:**
- `magnitude`: AB magnitude. Any finite number.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (8.90 minus the magnitude).

### st_magnitude

**In plain words:** Gives the ST magnitude of a source, when you know how much light it sends for each unit of wavelength. Use it to compare brightness in the ST system.

**Inputs:**
- `flux_density`: flux density per unit of wavelength, in erg per second per square centimetre per angstrom. Finite and above 0.

**Result:** The ST magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns minus 2.5 times the base-10 logarithm of the flux density, minus 21.10.

### flux_density_from_st

**In plain words:** Gives the flux density per angstrom of a source, when you know its ST magnitude. It is the reverse of `st_magnitude`.

**Inputs:**
- `magnitude`: ST magnitude. Any finite number.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times (magnitude plus 21.10).

### flux_nu_from_lambda

**In plain words:** Changes a flux density for each unit of wavelength into a flux density for each unit of frequency. Use it when one catalogue gives wavelength and another gives frequency.

**Inputs:**
- `flux_density`: per unit of wavelength, in erg per second per square centimetre per angstrom. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of frequency, in jansky.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It multiplies by the wavelength squared and a fixed unit factor.

### flux_lambda_from_nu

**In plain words:** Changes a flux density for each unit of frequency into a flux density for each unit of wavelength. It is the reverse of `flux_nu_from_lambda`.

**Inputs:**
- `flux_density`: per unit of frequency, in jansky. Any finite number, also below 0.
- `wavelength`: in angstrom. Finite and above 0.

**Result:** The flux density per unit of wavelength, in erg per second per square centimetre per angstrom.

**It fails when:** Fails with `InvalidInput` when `flux_density` is not finite, or `wavelength` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It divides by the wavelength squared and a fixed unit factor.

## Position of an object in the sky

These functions use the place of an object in the sky and the place of the observer on Earth. All angles are in radians.

### zenith_distance

**In plain words:** Tells you how far an object is from straight overhead. Use it before you find the airmass.

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The zenith distance, in radians, from 0 to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It uses the spherical law of cosines on the triangle of the pole, the zenith and the object.

### parallactic_angle

**In plain words:** Tells you how the up direction of the sky tilts at an object. Use it to know how a picture turns, or how the air splits colours.

**Inputs:**
- `hour_angle`: how far the object is west of the north-south line in the sky, in radians. Finite. West is positive.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The parallactic angle, in radians, from minus pi to pi.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object is at the zenith, where the angle has no value, or when the result is not finite.

**Method:** It takes the arctangent of two parts of the direction of the zenith.

### hour_angle_at_zenith_distance

**In plain words:** Tells you when an object reaches a zenith distance that you choose. Use it to find the time window in which an object is high enough.

**Inputs:**
- `zenith`: wanted zenith distance, in radians. From 0 to pi.
- `declination`: the angle of the object north of the sky equator, in radians. From minus pi/2 to pi/2.
- `latitude`: the angle of the observer north of the Earth equator, in radians. From minus pi/2 to pi/2.

**Result:** The hour angle, in radians, from 0 to pi. The object also reaches that distance at the same angle on the other side, with a minus sign.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the object never reaches that zenith distance at this latitude.

**Method:** It solves the spherical law of cosines for the hour angle.

## Magnitudes and brightness

A magnitude is a number for brightness. A star that is 5 magnitudes lower is 100 times brighter.

### magnitude_from_flux_ratio

**In plain words:** Tells you the difference in magnitude between two sources, when you know how many times one is brighter than the other.

**Inputs:**
- `ratio`: flux of the first source divided by flux of the second. No unit. Finite and above 0.

**Result:** The magnitude of the first source minus the magnitude of the second, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `ratio` is not finite or is 0 or below.

**Method:** It returns minus 2.5 times the base-10 logarithm of the ratio.

### flux_ratio_from_magnitude

**In plain words:** Tells you how many times brighter one source is than another, when you know the difference in their magnitudes.

**Inputs:**
- `magnitude_difference`: magnitude of the first source minus magnitude of the second, in magnitudes. Any finite number.

**Result:** The flux of the first source divided by the flux of the second. No unit.

**It fails when:** Fails with `InvalidInput` when `magnitude_difference` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of minus 0.4 times the difference.

### magnitude_sum

**In plain words:** Tells you the magnitude of two sources that you cannot see apart, for example a close pair of stars.

**Inputs:**
- `magnitude_1`: in magnitudes. Finite.
- `magnitude_2`: in magnitudes, in the same system. Finite.

**Result:** The magnitude of both sources together, in magnitudes.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It adds the two fluxes and changes the sum back into a magnitude.

### distance_modulus

**In plain words:** Tells you the difference between the apparent and the true brightness of a star, when you know its distance. It ignores dust.

**Inputs:**
- `distance_pc`: distance in parsec (1 parsec is about 3.26 light years). Finite and above 0.

**Result:** The distance modulus, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It returns 5 times the base-10 logarithm of the distance, minus 5.

### distance_from_modulus

**In plain words:** Tells you how far away a star is, when you know its distance modulus. It is the reverse of `distance_modulus`.

**Inputs:**
- `modulus`: apparent magnitude minus absolute magnitude, in magnitudes. Finite.

**Result:** The distance, in parsec.

**It fails when:** Fails with `InvalidInput` when `modulus` is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It returns 10 raised to the power of (modulus plus 5) divided by 5.

### absolute_magnitude

**In plain words:** Tells you how bright a star would look from 10 parsec away. Use it to compare stars at one fair distance.

**Inputs:**
- `magnitude`: apparent magnitude, in magnitudes. Finite.
- `distance_pc`: distance in parsec. Finite and above 0.

**Result:** The absolute magnitude, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `magnitude` is not finite, or `distance_pc` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It subtracts the distance modulus from the apparent magnitude.

### magnitude_per_pixel

**In plain words:** Tells you the magnitude in one pixel of a picture, when you know the brightness of the sky or of a nebula for each square arcsecond.

**Inputs:**
- `surface_brightness`: magnitudes for each square arcsecond. Finite.
- `pixel_area`: area of one pixel, in square arcseconds. Finite and above 0.

**Result:** The magnitude of one pixel, in magnitudes.

**It fails when:** Fails with `InvalidInput` when `surface_brightness` is not finite, or `pixel_area` is not finite or is 0 or below. Fails with `NoValue` when the result is not finite.

**Method:** It adds 2.5 times the base-10 logarithm of the pixel area.

### count_rate

**In plain words:** Tells you how many counts each second your camera records from a source, when you know its magnitude and the zero point of your camera.

**Inputs:**
- `magnitude`: of the source, in magnitudes. Finite.
- `zero_point`: the magnitude that gives 1 count in one time unit. Finite.

**Result:** The count rate, in counts for each time unit of the zero point.

**It fails when:** Fails with `InvalidInput` when an input is not finite. Fails with `NoValue` when the result is too large or not finite.

**Method:** It raises 10 to the power of 0.4 times (zero point minus magnitude).

## Telescope scale and optics

These functions link the length of your telescope to the angles in the picture.

### plate_scale

**In plain words:** Tells you how many radians of sky fit in one unit of length on the camera sensor. A longer telescope gives a smaller number.

**Inputs:**
- `focal_length`: length of the telescope focus. Finite and above 0. The result uses the same unit.

**Result:** Radians for each unit of length.

**It fails when:** Fails with `InvalidInput` when `focal_length` is not finite or is 0 or below.

**Method:** It returns 1 divided by the focal length.

### angular_size

**In plain words:** Tells you how much sky a pixel or a sensor covers, when you know its size and the focal length.

**Inputs:**
- `size`: length of the pixel or sensor, centred on the axis. Finite and at least 0.
- `focal_length`: in the same unit as `size`. Finite and above 0.

**Result:** The angle, in radians.

**It fails when:** Fails with `InvalidInput` when `size` is not finite or is below 0, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the arctangent of the size divided by twice the focal length.

### size_from_angle

**In plain words:** Tells you how long a patch of sky is on the sensor, when you know the angle.

**Inputs:**
- `angle`: in radians, at least 0 and less than pi.
- `focal_length`: above 0. The result uses its unit.

**Result:** The length on the sensor, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside 0 to pi, or `focal_length` is not finite or is 0 or below.

**Method:** It returns 2 times the focal length times the tangent of half the angle.

### focal_plane_angle

**In plain words:** Tells you the angle in the sky of a point on the sensor, when you know how far it is from the centre.

**Inputs:**
- `offset`: signed distance from the centre of the sensor. Any finite number.
- `focal_length`: in the same unit. Finite and above 0.

**Result:** The angle from the axis, in radians.

**It fails when:** Fails with `InvalidInput` when `offset` is not finite, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the arctangent of the offset divided by the focal length.

### focal_plane_offset

**In plain words:** Tells you where on the sensor a point of the sky lands, when you know its angle from the centre.

**Inputs:**
- `angle`: in radians, between minus pi/2 and pi/2, not including the ends.
- `focal_length`: above 0. The result uses its unit.

**Result:** The signed distance from the centre, in the unit of `focal_length`.

**It fails when:** Fails with `InvalidInput` when `angle` is not finite or is outside the range, or `focal_length` is not finite or is 0 or below.

**Method:** It returns the focal length times the tangent of the angle.

### diffraction_limit

**In plain words:** Tells you the smallest detail that a telescope can show, set by the wave nature of light.

**Inputs:**
- `wavelength`: of the light. Finite and above 0.
- `aperture`: diameter of the telescope opening, in the same unit as the wavelength. Finite and above 0.

**Result:** The radius of the first dark ring of the blur of a point, in radians.

**It fails when:** Fails with `InvalidInput` when `wavelength` or `aperture` is not finite or is 0 or below.

**Method:** It returns 1.22 times the wavelength divided by the aperture.

## Refraction

Refraction bends light in the air. A star looks higher in the sky than it is.

### refraction_from_apparent

**In plain words:** Tells you how much the air lifts a star, when you know where you see it.

**Inputs:**
- `apparent_zenith`: seen zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. No unit. At least 1 (air is about 1.0003).

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.

### refraction_from_true

**In plain words:** Tells you how much the air lifts a star, when you know where the star truly is.

**Inputs:**
- `true_zenith`: true zenith distance, in radians, from 0 to pi/2.
- `index`: refractive index of the air at the ground. At least 1.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside 0 to pi/2, or `index` is below 1 or not finite.

**Method:** It follows a ray through a flat layer of air with Snell's law.

### differential_refraction

**In plain words:** Tells you how far apart the air puts two colours of one star. Use it to plan a corrector for a camera.

**Inputs:**
- `true_zenith`: in radians, from 0 to pi/2.
- `index_1`: refractive index for the first colour. At least 1.
- `index_2`: refractive index for the second colour. At least 1.

**Result:** The difference between the two bends, in radians. It changes sign when you swap the colours.

**It fails when:** Fails with `InvalidInput` when `true_zenith` is outside its range, or an index is below 1 or not finite.

**Method:** It subtracts the two refraction values.

### refraction_tan_series

**In plain words:** Gives the bend of the air from a short formula with your own two coefficients. Use it when you already have coefficients for your site.

**Inputs:**
- `apparent_zenith`: in radians, at least 0 and less than pi/2.
- `a`: first coefficient, in radians. Finite.
- `b`: second coefficient, in radians. Finite.

**Result:** The size of the bend, in radians.

**It fails when:** Fails with `InvalidInput` when `apparent_zenith` is outside its range, or `a` or `b` is not finite. Fails with `NoValue` when the result is not finite.

**Method:** It returns a times the tangent of the zenith angle plus b times its cube.

## Signal and noise

Signal is the light of your target. Noise is the random change in your count. A higher ratio of the two gives a cleaner picture.

### signal_to_noise

**In plain words:** Tells you how clean a measurement will be, when you know the source, the sky, the camera and the exposure time.

**Inputs:**
- `source_rate`: electrons for each time unit from the whole source. Finite and at least 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.
- `exposure`: time, in the time unit of the rates. Finite and above 0.

**Result:** The signal-to-noise ratio. It has no unit.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when all noise and the source are 0, or the result is not finite.

**Method:** It divides the source count by the square root of the total variance of the counts.

### exposure_time

**In plain words:** Tells you how long to expose to reach the signal-to-noise ratio that you want.

**Inputs:**
- `snr`: wanted ratio. Finite and above 0.
- `source_rate`: electrons for each time unit. Finite and above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.

**Result:** The exposure time, in the time unit of the rates.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It solves the signal-to-noise equation, which is a quadratic, for the time.

### limiting_source_rate

**In plain words:** Tells you the faintest source that you can measure at the wanted ratio in a fixed exposure time.

**Inputs:**
- `snr`: wanted ratio. Finite and above 0.
- `exposure`: time, in the time unit of the rates. Finite and above 0.
- `sky_rate`: electrons for each pixel for each time unit from the sky. Finite and at least 0.
- `dark_rate`: electrons for each pixel for each time unit from the camera heat. Finite and at least 0.
- `read_noise`: electrons (rms) for each pixel from the camera read-out. Finite and at least 0.
- `pixels`: number of pixels in the aperture. A part of a pixel is allowed. Finite and above 0.

**Result:** The source rate, in electrons for each time unit from the whole source.

**It fails when:** Fails with `InvalidInput` when an input is not finite or is outside its range. Fails with `NoValue` when the result is not finite.

**Method:** It solves the signal-to-noise equation, which is a quadratic, for the source rate.

---
**[justanyone.com](https://justanyone.com)** is the home page of Kevin J. Rice, who makes this library.

Copyright (c) 2026 Kevin J. Rice. Licensed under the [MIT licence](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-MIT) or the [Apache Licence 2.0](https://github.com/ricemath/ricemath-beams/blob/main/LICENSE-APACHE), at your option.

<!-- user-page -->
