      *> Calls of the C functions that take tables. Each paragraph returns the
      *> C status in rm-fn-status and the error record in rm-beams-error-detail.
      *> A status other than 0 leaves the result record untouched. The f32 paragraphs
      *> that take a number BY VALUE call the shims of cobol/c/rm_cobol_f32.c, because
      *> a COBOL call passes a float as a double. They read the comp-2 inputs.
       rm-beams-loaded-reactions.
           call static "rm_beams_loaded_reactions" using
               by reference rm-beams-loaded-beam rm-beams-reactions
                   rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-loaded-at.
           call static "rm_beams_loaded_at" using
               by reference rm-beams-loaded-beam
               by value rm-fn-x rm-fn-e rm-fn-i
               by reference rm-beams-response rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-loaded-extremes.
           call static "rm_beams_loaded_extremes" using
               by reference rm-beams-loaded-beam
               by value rm-fn-e rm-fn-i
               by reference rm-beams-extremes rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-loaded-reactions-f32.
           call static "rm_beams_loaded_reactions_f32" using
               by reference rm-beams-loaded-beam-f32 rm-beams-reactions-f32
                   rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-loaded-at-f32.
           call static "rm_cob_loaded_at_f32" using
               by reference rm-beams-loaded-beam-f32
               by value rm-fn-x rm-fn-e rm-fn-i
               by reference rm-beams-response-f32 rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-loaded-extremes-f32.
           call static "rm_cob_loaded_extremes_f32" using
               by reference rm-beams-loaded-beam-f32
               by value rm-fn-e rm-fn-i
               by reference rm-beams-extremes-f32 rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-moving-max-moment.
           call static "rm_beams_moving_max_moment" using
               by value rm-fn-length
               by reference rm-fn-axles
               by value rm-fn-axle-count
               by reference rm-fn-spacings
               by value rm-fn-spacing-count
               by reference rm-beams-moving-moment rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-moving-max-moment-at.
           call static "rm_beams_moving_max_moment_at" using
               by value rm-fn-length rm-fn-section
               by reference rm-fn-axles
               by value rm-fn-axle-count
               by reference rm-fn-spacings
               by value rm-fn-spacing-count
               by reference rm-beams-moving-moment rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-moving-max-moment-f32.
           call static "rm_cob_moving_max_moment_f32" using
               by value rm-fn-length
               by reference rm-fn-axles-f32
               by value rm-fn-axle-count
               by reference rm-fn-spacings-f32
               by value rm-fn-spacing-count
               by reference rm-beams-moving-moment-f32 rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-moving-max-moment-at-f32.
           call static "rm_cob_moving_max_moment_at_f32" using
               by value rm-fn-length rm-fn-section
               by reference rm-fn-axles-f32
               by value rm-fn-axle-count
               by reference rm-fn-spacings-f32
               by value rm-fn-spacing-count
               by reference rm-beams-moving-moment-f32 rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-continuous-span-ends.
           call static "rm_beams_continuous_span_ends" using
               by reference rm-fn-spans
               by value rm-fn-span-count
               by reference rm-fn-span-ends rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-continuous-at.
           call static "rm_beams_continuous_at" using
               by reference rm-fn-spans
               by value rm-fn-span-count rm-fn-span-index
                   rm-fn-x rm-fn-e rm-fn-i
               by reference rm-beams-response rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-continuous-span-ends-f32.
           call static "rm_beams_continuous_span_ends_f32" using
               by reference rm-fn-spans-f32
               by value rm-fn-span-count
               by reference rm-fn-span-ends-f32 rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-continuous-at-f32.
           call static "rm_cob_continuous_at_f32" using
               by reference rm-fn-spans-f32
               by value rm-fn-span-count rm-fn-span-index
                   rm-fn-x rm-fn-e rm-fn-i
               by reference rm-beams-response-f32 rm-beams-error-detail
               returning rm-fn-status
           end-call.
       rm-beams-kind-name.
           call static "rm_beams_kind_name" using
               by value rm-fn-kind returning rm-fn-text
           end-call.
       rm-beams-version.
           call static "rm_beams_version" returning rm-fn-text
           end-call.
