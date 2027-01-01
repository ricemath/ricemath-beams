# Language coverage of the C library

Each C function of `capi/include/ricemath_beams.h` and `capi/include/ricemath_beams_uncertain.h` has a call in
each language package, or a line here with the language, the function and a reason. The tests of the
packages read the headers and fail when a function has neither. The cross-language check also reads
the lower-case table below. It accepts the alternate names and precision rules in that table. Functions
that still need an implementation are listed in `tools/language_gaps/LANGUAGE.txt`; each list may only shrink.

`tools/language_gaps/LANGUAGE.txt`: change only the file of your language, with
`python3 -I tools/check_language_functions.py --write`. After a merge conflict in
`tools/language_gaps.txt` or in this folder: take the version of the base (when the base does not have the
file, `git rm` it), then run the same command. Never join both sides: this brings back lines of finished
functions.

A row has the language, the C function and the reason.

| Language | C function | Reason |
|---|---|---|
| Kotlin | rm_beams_at_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_at_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_beam_check | It gives a record of several results; the single functions that it joins are in this language. |
| Kotlin | rm_beams_beam_check_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| Kotlin | rm_beams_extremes_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_extremes_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_deflection_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_deflection_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_moment_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_moment_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_reaction_a_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_reaction_a_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_reaction_b_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_reaction_b_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_shear_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_shear_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_slope_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_influence_slope_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_note_text | The Java layer reads the note text of each result and shows it in warnings(); Kotlin has no own native call. |
| Kotlin | rm_beams_reactions_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_reactions_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| PHP | rm_beams_at_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_at_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_beam_check | It gives a record of several results; the single functions that it joins are in this language. |
| PHP | rm_beams_beam_check_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| PHP | rm_beams_extremes_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_extremes_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_deflection_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_deflection_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_moment_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_moment_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_reaction_a_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_reaction_a_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_reaction_b_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_reaction_b_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_shear_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_shear_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_slope_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_influence_slope_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_reactions_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_reactions_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| Swift | rm_beams_at_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_at_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_beam_check | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_beams_beam_check_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_beams_extremes_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_extremes_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_deflection_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_deflection_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_moment_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_moment_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_reaction_a_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_reaction_a_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_reaction_b_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_reaction_b_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_shear_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_shear_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_slope_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_influence_slope_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_reactions_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_reactions_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |

The following rows use the folder name and the C function name without `rm_beams_`. An asterisk matches
any part of a name. The existing language-specific checks continue to use the full C names above.

| language | function | reason |
|---|---|---|
| ada | beam_check | The native Ada packages expose influence, moving-load, superposition, continuous and stiffness calculations; they have no closed-form beam case type required by this combined check. |
| ada | kind_name | The native Ada API has no numbered closed-form beam kind; its packages use typed supports and loads instead of the C beam-kind enumeration. |
| wasm | *_f32* | The name is the corresponding method under `f32`, with measured inputs selecting uncertainty; precision is a namespace instead of a suffix. |
| wasm | at_u | The name is `f64.at` with measured inputs. |
| wasm | reactions_u | The name is `f64.reactions` with measured inputs. |
| wasm | extremes_u | The name is `f64.extremes` with measured inputs. |
| wasm | influence_*_u | The name is the corresponding `f64.influenceReactionA`, `influenceReactionB`, `influenceShear`, `influenceMoment`, `influenceDeflection`, or `influenceSlope` method with measured inputs. |
| wasm | kind_name | The name is `kinds[index]`, the frozen array of beam kind names. |
| java | *_f32* | The name is the corresponding method overloaded on `float` or `BeamF32` for plain calls; measured calls use double precision and have no float overload. |
| java | at_u | The name is `Beams.at(MeasuredBeam, Measured, Measured, Measured)`. |
| java | influence_*_u | The name is the corresponding influence method overloaded on `Measured` inputs. |
| java | influence_*_propagate | The name is `Beams.influencePropagate`, with the influence function name as its first argument. |
| r | *_f32* | R numeric vectors contain doubles; this package calls the double precision C entry points. |
| r | at_u | The name is `at` with an uncertain beam or uncertain scalar inputs. |
| r | reactions_u | The name is `reactions` with an uncertain beam. |
| r | extremes_u | The name is `extremes` with an uncertain beam or uncertain scalar inputs. |
| r | influence_*_u | The name is the corresponding influence function with uncertain inputs. |
| excel | *_f32* | Office.js worksheet numbers are doubles; these worksheet functions use the double precision engine. |
| excel-xll | *_f32* | Excel numeric cells hold doubles; the XLL marshals them through the double precision C entry points. |
| matlab | at_f32 | The name is `ricemath.beams.at` with single inputs. |
| matlab | at*_u | The name is `ricemath.beams.at` with measured structs; single inputs select single precision. |
| matlab | reactions_f32 | The name is `ricemath.beams.reactions` with single inputs. |
| matlab | reactions*_u | The name is `ricemath.beams.reactions` with measured structs; single inputs select single precision. |
| matlab | extremes_f32 | The name is `ricemath.beams.extremes` with single inputs. |
| matlab | extremes*_u | The name is `ricemath.beams.extremes` with measured structs; single inputs select single precision. |
| matlab | influence_*_f32 | The name is the corresponding `ricemath.beams.influence_*` function with single inputs. |
| matlab | influence_*_f32_u | The name is the corresponding `ricemath.beams.influence_*` function with single measured inputs. |
| matlab | influence_*_u | The name is the corresponding `ricemath.beams.influence_*` function with measured structs. |
| matlab | *_propagate | The public measured-input interface carries one value and deviation per scalar. It has no correlation-matrix argument, so it can express independent propagation only. |
| matlab | loaded_*_f32 | The name is the corresponding `ricemath.beams.loaded_*` function with single inputs. |
| matlab | continuous_*_f32 | The name is the corresponding `ricemath.beams.continuous_*` function with single inputs. |
| matlab | moving_*_f32 | The name is the corresponding `ricemath.beams.moving_*` function with single inputs. |
| matlab | search_extremes_f32 | The name is `ricemath.beams.search_extremes` with single inputs. |
| matlab | stiffness_*_f32 | The name is the corresponding `ricemath.beams.stiffness_*` function with single inputs. |
| perl | *_u | The name is the corresponding package function with measured records; that dispatches to C uncertainty propagation. |
| perl | *_propagate | The public measured-record interface rejects correlations. It can express independent propagation but cannot pass the correlation matrix of the C propagation entry points. |
| go | at_f32* | The name is `At` or `AtU` on a beam instantiated with `float32`; propagation functions use the beam type as a name prefix. |
| go | reactions_f32* | The name is `Reactions` or `ReactionsU` on a beam instantiated with `float32`; propagation functions use the beam type as a name prefix. |
| go | extremes_f32* | The name is `Extremes` or `ExtremesU` on a beam instantiated with `float32`; propagation functions use the beam type as a name prefix. |
| go | at_propagate | The name is the beam-specific function, such as `SimpleUniformAtPropagate`, instantiated with the required float type. |
| go | reactions_propagate | The name is the beam-specific function, such as `SimpleUniformReactionsPropagate`, instantiated with the required float type. |
| go | extremes_propagate | The name is the beam-specific function, such as `SimpleUniformExtremesPropagate`, instantiated with the required float type. |
| go | influence_*_f32* | The name is the corresponding generic influence function instantiated with `float32`. |
| go | continuous_extremes_f32 | The name is `ContinuousExtremes[float32]`. |
| go | loaded_*_f32 | The name is the corresponding `LoadedBeam[float32]` method. |
| go | stiffness_*_f32 | The name is `StiffnessSolve[float32]` or `StiffnessAt[float32]`. |

| Kotlin | rm_beams_influence_deflection_i64 | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_deflection_ratio | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_moment_i64 | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_moment_ratio | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_reaction_a_i64 | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_reaction_a_ratio | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_reaction_b_i64 | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_reaction_b_ratio | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_shear_i64 | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_shear_ratio | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_slope_i64 | the forms of this language come with its own task |
| Kotlin | rm_beams_influence_slope_ratio | the forms of this language come with its own task |
| PHP | rm_beams_influence_deflection_i64 | the forms of this language come with its own task |
| PHP | rm_beams_influence_deflection_ratio | the forms of this language come with its own task |
| PHP | rm_beams_influence_moment_i64 | the forms of this language come with its own task |
| PHP | rm_beams_influence_moment_ratio | the forms of this language come with its own task |
| PHP | rm_beams_influence_reaction_a_i64 | the forms of this language come with its own task |
| PHP | rm_beams_influence_reaction_a_ratio | the forms of this language come with its own task |
| PHP | rm_beams_influence_reaction_b_i64 | the forms of this language come with its own task |
| PHP | rm_beams_influence_reaction_b_ratio | the forms of this language come with its own task |
| PHP | rm_beams_influence_shear_i64 | the forms of this language come with its own task |
| PHP | rm_beams_influence_shear_ratio | the forms of this language come with its own task |
| PHP | rm_beams_influence_slope_i64 | the forms of this language come with its own task |
| PHP | rm_beams_influence_slope_ratio | the forms of this language come with its own task |
| Swift | rm_beams_influence_deflection_i64 | the forms of this language come with its own task |
| Swift | rm_beams_influence_deflection_ratio | the forms of this language come with its own task |
| Swift | rm_beams_influence_moment_i64 | the forms of this language come with its own task |
| Swift | rm_beams_influence_moment_ratio | the forms of this language come with its own task |
| Swift | rm_beams_influence_reaction_a_i64 | the forms of this language come with its own task |
| Swift | rm_beams_influence_reaction_a_ratio | the forms of this language come with its own task |
| Swift | rm_beams_influence_reaction_b_i64 | the forms of this language come with its own task |
| Swift | rm_beams_influence_reaction_b_ratio | the forms of this language come with its own task |
| Swift | rm_beams_influence_shear_i64 | the forms of this language come with its own task |
| Swift | rm_beams_influence_shear_ratio | the forms of this language come with its own task |
| Swift | rm_beams_influence_slope_i64 | the forms of this language come with its own task |
| Swift | rm_beams_influence_slope_ratio | the forms of this language come with its own task |
| ada | influence_deflection_i64 | the forms of this language come with its own task |
| ada | influence_deflection_ratio | the forms of this language come with its own task |
| ada | influence_moment_i64 | the forms of this language come with its own task |
| ada | influence_moment_ratio | the forms of this language come with its own task |
| ada | influence_reaction_a_i64 | the forms of this language come with its own task |
| ada | influence_reaction_a_ratio | the forms of this language come with its own task |
| ada | influence_reaction_b_i64 | the forms of this language come with its own task |
| ada | influence_reaction_b_ratio | the forms of this language come with its own task |
| ada | influence_shear_i64 | the forms of this language come with its own task |
| ada | influence_shear_ratio | the forms of this language come with its own task |
| ada | influence_slope_i64 | the forms of this language come with its own task |
| ada | influence_slope_ratio | the forms of this language come with its own task |
| cobol | influence_deflection_i64 | the forms of this language come with its own task |
| cobol | influence_deflection_ratio | the forms of this language come with its own task |
| cobol | influence_moment_i64 | the forms of this language come with its own task |
| cobol | influence_moment_ratio | the forms of this language come with its own task |
| cobol | influence_reaction_a_i64 | the forms of this language come with its own task |
| cobol | influence_reaction_a_ratio | the forms of this language come with its own task |
| cobol | influence_reaction_b_i64 | the forms of this language come with its own task |
| cobol | influence_reaction_b_ratio | the forms of this language come with its own task |
| cobol | influence_shear_i64 | the forms of this language come with its own task |
| cobol | influence_shear_ratio | the forms of this language come with its own task |
| cobol | influence_slope_i64 | the forms of this language come with its own task |
| cobol | influence_slope_ratio | the forms of this language come with its own task |
| csharp | influence_deflection_i64 | the forms of this language come with its own task |
| csharp | influence_deflection_ratio | the forms of this language come with its own task |
| csharp | influence_moment_i64 | the forms of this language come with its own task |
| csharp | influence_moment_ratio | the forms of this language come with its own task |
| csharp | influence_reaction_a_i64 | the forms of this language come with its own task |
| csharp | influence_reaction_a_ratio | the forms of this language come with its own task |
| csharp | influence_reaction_b_i64 | the forms of this language come with its own task |
| csharp | influence_reaction_b_ratio | the forms of this language come with its own task |
| csharp | influence_shear_i64 | the forms of this language come with its own task |
| csharp | influence_shear_ratio | the forms of this language come with its own task |
| csharp | influence_slope_i64 | the forms of this language come with its own task |
| csharp | influence_slope_ratio | the forms of this language come with its own task |
| excel | influence_deflection_i64 | the forms of this language come with its own task |
| excel | influence_deflection_ratio | the forms of this language come with its own task |
| excel | influence_moment_i64 | the forms of this language come with its own task |
| excel | influence_moment_ratio | the forms of this language come with its own task |
| excel | influence_reaction_a_i64 | the forms of this language come with its own task |
| excel | influence_reaction_a_ratio | the forms of this language come with its own task |
| excel | influence_reaction_b_i64 | the forms of this language come with its own task |
| excel | influence_reaction_b_ratio | the forms of this language come with its own task |
| excel | influence_shear_i64 | the forms of this language come with its own task |
| excel | influence_shear_ratio | the forms of this language come with its own task |
| excel | influence_slope_i64 | the forms of this language come with its own task |
| excel | influence_slope_ratio | the forms of this language come with its own task |
| excel-xll | influence_deflection_i64 | the forms of this language come with its own task |
| excel-xll | influence_deflection_ratio | the forms of this language come with its own task |
| excel-xll | influence_moment_i64 | the forms of this language come with its own task |
| excel-xll | influence_moment_ratio | the forms of this language come with its own task |
| excel-xll | influence_reaction_a_i64 | the forms of this language come with its own task |
| excel-xll | influence_reaction_a_ratio | the forms of this language come with its own task |
| excel-xll | influence_reaction_b_i64 | the forms of this language come with its own task |
| excel-xll | influence_reaction_b_ratio | the forms of this language come with its own task |
| excel-xll | influence_shear_i64 | the forms of this language come with its own task |
| excel-xll | influence_shear_ratio | the forms of this language come with its own task |
| excel-xll | influence_slope_i64 | the forms of this language come with its own task |
| excel-xll | influence_slope_ratio | the forms of this language come with its own task |
| fortran | influence_deflection_i64 | the forms of this language come with its own task |
| fortran | influence_deflection_ratio | the forms of this language come with its own task |
| fortran | influence_moment_i64 | the forms of this language come with its own task |
| fortran | influence_moment_ratio | the forms of this language come with its own task |
| fortran | influence_reaction_a_i64 | the forms of this language come with its own task |
| fortran | influence_reaction_a_ratio | the forms of this language come with its own task |
| fortran | influence_reaction_b_i64 | the forms of this language come with its own task |
| fortran | influence_reaction_b_ratio | the forms of this language come with its own task |
| fortran | influence_shear_i64 | the forms of this language come with its own task |
| fortran | influence_shear_ratio | the forms of this language come with its own task |
| fortran | influence_slope_i64 | the forms of this language come with its own task |
| fortran | influence_slope_ratio | the forms of this language come with its own task |
| go | influence_deflection_i64 | the forms of this language come with its own task |
| go | influence_deflection_ratio | the forms of this language come with its own task |
| go | influence_moment_i64 | the forms of this language come with its own task |
| go | influence_moment_ratio | the forms of this language come with its own task |
| go | influence_reaction_a_i64 | the forms of this language come with its own task |
| go | influence_reaction_a_ratio | the forms of this language come with its own task |
| go | influence_reaction_b_i64 | the forms of this language come with its own task |
| go | influence_reaction_b_ratio | the forms of this language come with its own task |
| go | influence_shear_i64 | the forms of this language come with its own task |
| go | influence_shear_ratio | the forms of this language come with its own task |
| go | influence_slope_i64 | the forms of this language come with its own task |
| go | influence_slope_ratio | the forms of this language come with its own task |
| java | influence_deflection_i64 | the forms of this language come with its own task |
| java | influence_deflection_ratio | the forms of this language come with its own task |
| java | influence_moment_i64 | the forms of this language come with its own task |
| java | influence_moment_ratio | the forms of this language come with its own task |
| java | influence_reaction_a_i64 | the forms of this language come with its own task |
| java | influence_reaction_a_ratio | the forms of this language come with its own task |
| java | influence_reaction_b_i64 | the forms of this language come with its own task |
| java | influence_reaction_b_ratio | the forms of this language come with its own task |
| java | influence_shear_i64 | the forms of this language come with its own task |
| java | influence_shear_ratio | the forms of this language come with its own task |
| java | influence_slope_i64 | the forms of this language come with its own task |
| java | influence_slope_ratio | the forms of this language come with its own task |
| matlab | influence_deflection_i64 | the forms of this language come with its own task |
| matlab | influence_deflection_ratio | the forms of this language come with its own task |
| matlab | influence_moment_i64 | the forms of this language come with its own task |
| matlab | influence_moment_ratio | the forms of this language come with its own task |
| matlab | influence_reaction_a_i64 | the forms of this language come with its own task |
| matlab | influence_reaction_a_ratio | the forms of this language come with its own task |
| matlab | influence_reaction_b_i64 | the forms of this language come with its own task |
| matlab | influence_reaction_b_ratio | the forms of this language come with its own task |
| matlab | influence_shear_i64 | the forms of this language come with its own task |
| matlab | influence_shear_ratio | the forms of this language come with its own task |
| matlab | influence_slope_i64 | the forms of this language come with its own task |
| matlab | influence_slope_ratio | the forms of this language come with its own task |
| perl | influence_deflection_i64 | the forms of this language come with its own task |
| perl | influence_deflection_ratio | the forms of this language come with its own task |
| perl | influence_moment_i64 | the forms of this language come with its own task |
| perl | influence_moment_ratio | the forms of this language come with its own task |
| perl | influence_reaction_a_i64 | the forms of this language come with its own task |
| perl | influence_reaction_a_ratio | the forms of this language come with its own task |
| perl | influence_reaction_b_i64 | the forms of this language come with its own task |
| perl | influence_reaction_b_ratio | the forms of this language come with its own task |
| perl | influence_shear_i64 | the forms of this language come with its own task |
| perl | influence_shear_ratio | the forms of this language come with its own task |
| perl | influence_slope_i64 | the forms of this language come with its own task |
| perl | influence_slope_ratio | the forms of this language come with its own task |
| r | influence_deflection_i64 | the forms of this language come with its own task |
| r | influence_deflection_ratio | the forms of this language come with its own task |
| r | influence_moment_i64 | the forms of this language come with its own task |
| r | influence_moment_ratio | the forms of this language come with its own task |
| r | influence_reaction_a_i64 | the forms of this language come with its own task |
| r | influence_reaction_a_ratio | the forms of this language come with its own task |
| r | influence_reaction_b_i64 | the forms of this language come with its own task |
| r | influence_reaction_b_ratio | the forms of this language come with its own task |
| r | influence_shear_i64 | the forms of this language come with its own task |
| r | influence_shear_ratio | the forms of this language come with its own task |
| r | influence_slope_i64 | the forms of this language come with its own task |
| r | influence_slope_ratio | the forms of this language come with its own task |
| wasm | influence_deflection_i64 | the forms of this language come with its own task |
| wasm | influence_deflection_ratio | the forms of this language come with its own task |
| wasm | influence_moment_i64 | the forms of this language come with its own task |
| wasm | influence_moment_ratio | the forms of this language come with its own task |
| wasm | influence_reaction_a_i64 | the forms of this language come with its own task |
| wasm | influence_reaction_a_ratio | the forms of this language come with its own task |
| wasm | influence_reaction_b_i64 | the forms of this language come with its own task |
| wasm | influence_reaction_b_ratio | the forms of this language come with its own task |
| wasm | influence_shear_i64 | the forms of this language come with its own task |
| wasm | influence_shear_ratio | the forms of this language come with its own task |
| wasm | influence_slope_i64 | the forms of this language come with its own task |
| wasm | influence_slope_ratio | the forms of this language come with its own task |

Python keeps the new symbols for C callers; they are not Python wrappers.

| Language | C function | Reason |
|---|---|---|
| Python | rm_beams_influence_reaction_a_ratio | the forms of this language come with its own task |
| Python | rm_beams_influence_reaction_a_i64 | the forms of this language come with its own task |
| Python | rm_beams_influence_reaction_b_ratio | the forms of this language come with its own task |
| Python | rm_beams_influence_reaction_b_i64 | the forms of this language come with its own task |
| Python | rm_beams_influence_shear_ratio | the forms of this language come with its own task |
| Python | rm_beams_influence_shear_i64 | the forms of this language come with its own task |
| Python | rm_beams_influence_moment_ratio | the forms of this language come with its own task |
| Python | rm_beams_influence_moment_i64 | the forms of this language come with its own task |
| Python | rm_beams_influence_deflection_ratio | the forms of this language come with its own task |
| Python | rm_beams_influence_deflection_i64 | the forms of this language come with its own task |
| Python | rm_beams_influence_slope_ratio | the forms of this language come with its own task |
| Python | rm_beams_influence_slope_i64 | the forms of this language come with its own task |
