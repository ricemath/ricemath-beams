# First steps with pyrmathbeams

This notebook shows the Python package of the beam library. It needs no other setup.

The library computes beam responses. A beam is a long bar on supports. A load bends it. The library gives the moment, the deflection and the support forces.

Units in this notebook: m for length, kN for force, kN/m for load, kN·m for moment, and kN/m² for the modulus E. The second moment of area I is in m⁴.

The library does not convert units. Keep every input in the same units.

## Install the package

Run this cell once. It installs the package from the Python package index.

```python
%pip install -q pyrmathbeams==0.1.2
```

## Import and check the version

```python
import pyrmathbeams as beams

print(beams.__version__)
```

## Task 1: a simply supported beam under a uniform load

A simply supported beam rests on two supports at its ends. This beam has a span of 6 m and a load of 10 kN/m. The modulus E is 210 000 000 kN/m² and I is 8e-5 m⁴.

The function takes the beam as a pair. The first item is the beam kind. The second item holds the span and the load.

```python
beam = (beams.BeamKind.SIMPLE_UNIFORM, (6.0, 10.0))
extremes = beams.search_extremes(beam, 210e6, 8.0e-5, [])

print(extremes.moment_value)
print(extremes.moment_x)
print(extremes.deflection_value)
print(extremes.deflection_x)
```

The largest moment is at mid span, at 3 m. The deflection is negative, so the beam bends down.

## Task 2: a continuous beam with two equal spans

A continuous beam rests on more than two supports. This beam has two spans of 4 m. Each span carries 3 kN/m.

Each span is a tuple of four numbers: the length in m, the load w in kN/m, the point force p in kN and its position a in m.

```python
spans = [(4.0, 3.0, 0.0, 0.0), (4.0, 3.0, 0.0, 0.0)]
ends = beams.continuous_span_ends(spans)

print(ends[0].moment_right)
print(ends[0].shear_left)
```

The moment at the middle support is negative. It is hogging: the top of the beam is in tension.

The response at 4 m along the first span, which is the middle support, gives the same moment.

```python
middle = beams.continuous_at(spans, 0, 4.0, 210e6, 8.0e-5)

print(middle.moment)
```

## Task 3: the largest moment under moving axles

A truck or crane has axles. This train has two axles of 10 kN each. The axles are 2 m apart. The span is 10 m.

The function gives the largest moment anywhere on the span. A second function fixes the section, here at 5 m.

```python
anywhere = beams.moving_max_moment(10.0, [10.0, 10.0], [2.0])
at_mid = beams.moving_max_moment_at(10.0, 5.0, [10.0, 10.0], [2.0])

print(anywhere.value)
print(at_mid.value)
```

## A table made with a loop

This loop makes a table for four spans. Each span carries 10 kN/m.

```python
print("span m   moment kN·m")
for length in [4.0, 6.0, 8.0, 10.0]:
    result = beams.search_extremes((beams.BeamKind.SIMPLE_UNIFORM, (length, 10.0)), 210e6, 8.0e-5, [])
    print(f"{length:6.1f}   {result.moment_value:10.4f}")
```

## Exercise

A simply supported beam has a span of 8 m and a load of 10 kN/m. Find its largest moment. Use the formula w L² / 8. Then check your answer with the library in the next cell.

The answer is 80 kN·m, at mid span.

```python
check = beams.search_extremes((beams.BeamKind.SIMPLE_UNIFORM, (8.0, 10.0)), 210e6, 8.0e-5, [])

print(check.moment_value)
```

## Read an error

The library checks its inputs. A negative span is not valid. The next cell catches the error and prints it.

```python
try:
    beams.search_extremes((beams.BeamKind.SIMPLE_UNIFORM, (-6.0, 10.0)), 210e6, 8.0e-5, [])
except beams.BeamsError as error:
    print(type(error).__name__)
    print(error)
```

The error name tells you the kind of problem. Here the span must be greater than zero. Correct the named input and run the cell again.

## Where to read more

The function page lists each function with its inputs and results. The source code is on GitHub.

- Function page: https://github.com/ricemath/ricemath-beams/blob/main/docs/pages/functions.md
- Python package: https://github.com/ricemath/ricemath-beams/blob/main/python/README.md
- Source code: https://github.com/ricemath/ricemath-beams/tree/main/python/pyrmathbeams
