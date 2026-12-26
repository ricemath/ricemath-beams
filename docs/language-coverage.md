# Language coverage of the C library

Each C function of `capi/include/ricemath_beams.h` and `capi/include/ricemath_beams_uncertain.h` has a call in
each language package, or a line here with the language, the function and a reason. The tests of the
packages read the headers and fail when a function has neither.

A row has the language, the C function and the reason.

| Language | C function | Reason |
|---|---|---|
| Kotlin | rm_beams_at_f32_propagate | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
| Kotlin | rm_beams_at_f32_u | The Java package has no single precision form of an uncertain call; the result stays in double precision, so Kotlin uses the double form. |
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
| Kotlin | rm_beams_beam_check | It gives a record of several results; the single functions that it joins are in this language. |
| Kotlin | rm_beams_beam_check_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| PHP | rm_beams_at_f32_propagate | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
| PHP | rm_beams_at_f32_u | The PHP package has no single precision form of an uncertain call; the result stays in double precision, so PHP uses the double form. |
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
| PHP | rm_beams_beam_check | It gives a record of several results; the single functions that it joins are in this language. |
| PHP | rm_beams_beam_check_f32 | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_beams_at_f32_propagate | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
| Swift | rm_beams_at_f32_u | The Swift package has no single precision form of an uncertain call; the result stays in double precision, so Swift uses the double form. |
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
| Swift | rm_beams_beam_check | It gives a record of several results; the single functions that it joins are in this language. |
| Swift | rm_beams_beam_check_f32 | It gives a record of several results; the single functions that it joins are in this language. |
