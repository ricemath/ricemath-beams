       >>source format free
*> Replays the rows of tests/fixtures/beams.tsv and beams_f32.tsv for the seven
*> functions that take tables: loaded_reactions, loaded_at, loaded_extremes,
*> moving_max_moment, moving_max_moment_at, continuous_span_ends, continuous_at.
*> Compile with -Wno-possible-truncate: a move of a double to a float must keep inf.
*> Each value must satisfy |y - o| <= k * eps * scale. Each error row must fail
*> with the field that the fixture names.
identification division.
program-id. functions-reference.
environment division.
input-output section.
file-control.
    select reference-file assign to file-name
        organization line sequential file status file-status.
data division.
file section.
fd reference-file.
01 reference-line pic x(8192).
working-storage section.
copy "rm-types.cpy".
copy "rm-functions.cpy".
01 file-name pic x(64).
01 file-status pic xx.
01 f32-mode binary-long value 0.
01 row-columns.
  02 column-text pic x(4096) occurs 7.
01 ctor-text pic x(4096).
01 call-text pic x(4096).
01 list-text pic x(4096).
01 list-pointer binary-long.
01 list-length binary-long.
01 work-token pic x(128).
01 work-values.
  02 work-val usage comp-2 occurs 128.
  02 work-inf pic 9 occurs 128.
01 work-count binary-long.
01 ctor-values.
  02 ctor-val usage comp-2 occurs 128.
  02 ctor-inf pic 9 occurs 128.
01 ctor-count binary-long.
01 call-values.
  02 call-val usage comp-2 occurs 128.
  02 call-inf pic 9 occurs 128.
01 call-count binary-long.
01 o-values.
  02 o-val usage comp-2 occurs 128.
  02 o-inf pic 9 occurs 128.
01 o-count binary-long.
01 scale-values.
  02 scale-val usage comp-2 occurs 128.
  02 scale-inf pic 9 occurs 128.
01 scale-count binary-long.
01 got-values.
  02 got-val usage comp-2 occurs 128.
01 got-count binary-long.
01 k-val usage comp-2.
01 eps-val usage comp-2.
01 delta-value usage comp-2.
01 tolerance-value usage comp-2.
01 input-number pic x(4096).
01 mantissa-text pic x(4096).
01 parsed-number usage comp-2.
01 function-name pic x(32).
01 what-name pic x(32).
01 error-tag pic x(64).
01 error-kind pic x(32).
01 error-field pic x(64).
01 base binary-long.
01 loads-count binary-long.
01 q binary-long.
01 j binary-long.
01 at-pos binary-long.
01 count-rows binary-long value 0.
01 count-errors binary-long value 0.
01 count-skipped binary-long value 0.
01 seen-counts.
  02 seen binary-long occurs 7 value 0.
01 seen-index binary-long.
01 is-error binary-long.
linkage section.
01 library-text pic x(64).
procedure division.
    move "tests/fixtures/beams.tsv" to file-name
    move 0 to f32-mode
    compute eps-val = 2 ** -52 end-compute
    perform replay-file
    move "tests/fixtures/beams_f32.tsv" to file-name
    move 1 to f32-mode
    compute eps-val = 2 ** -23 end-compute
    perform replay-file
    move 0 to rm-fn-kind
    perform rm-beams-kind-name
    if rm-fn-text = null perform failed end-if
    set address of library-text to rm-fn-text
    if library-text(1:12) not = "simple_point" perform failed end-if
    move 4294967295 to rm-fn-kind
    perform rm-beams-kind-name
    if rm-fn-text not = null perform failed end-if
    perform rm-beams-version
    if rm-fn-text = null perform failed end-if
    set address of library-text to rm-fn-text
    if library-text(1:5) not = "0.2.0" perform failed end-if
    perform varying j from 1 by 1 until j > 7
        if j not = 2 and j not = 3 and seen(j) = 0 perform failed end-if
    end-perform
    display "COBOL function reference: " count-rows " rows passed, "
        count-errors " error rows, " count-skipped " rows not for these functions"
    end-display
    goback.
replay-file.
    open input reference-file
    if file-status not = "00" perform failed end-if
    perform until file-status = "10"
        read reference-file end-read
        evaluate file-status
        when "00"
            if reference-line(1:1) not = "#" perform reference-row end-if
        when "10" continue
        when other perform failed
        end-evaluate
    end-perform
    close reference-file.
reference-row.
    initialize row-columns
    unstring reference-line delimited by x"09" into
        column-text(1) column-text(2) column-text(3) column-text(4)
        column-text(5) column-text(6) column-text(7) end-unstring
    move function trim(column-text(1)) to function-name
    move function trim(column-text(2)) to what-name
    move 0 to is-error
    if column-text(5)(1:4) = "err:" move 1 to is-error end-if
    move 0 to seen-index
    evaluate function-name
    when "loaded_beam" when "loaded_beam_supports"
        if what-name = "new" and is-error = 0 add 1 to count-skipped end-add
        else move 1 to seen-index perform engine-row end-if
    when "moving_max_moment_at" move 4 to seen-index perform moving-row
    when "moving_max_moment" move 5 to seen-index perform moving-row
    when "continuous_span_ends" move 6 to seen-index perform continuous-row
    when "continuous_at" move 7 to seen-index perform continuous-row
    when other add 1 to count-skipped end-add
    end-evaluate.
split-args.
    move spaces to ctor-text call-text
    unstring column-text(4) delimited by ";" into ctor-text call-text end-unstring
    move ctor-text to list-text
    perform parse-list
    move work-values to ctor-values
    move work-count to ctor-count
    move call-text to list-text
    perform parse-list
    move work-values to call-values
    move work-count to call-count.
expected-values.
    if is-error = 0
        move column-text(5) to list-text
        perform parse-list
        move work-values to o-values
        move work-count to o-count
        move column-text(6) to list-text
        perform parse-list
        move work-values to scale-values
        move work-count to scale-count
        compute k-val = function numval(function trim(column-text(7))) end-compute
    end-if.
engine-row.
    perform split-args
    perform expected-values
    initialize rm-fn-loads rm-fn-loads-f32 rm-beams-loaded-beam
        rm-beams-loaded-beam-f32 rm-beams-reactions rm-beams-response
        rm-beams-extremes rm-beams-reactions-f32 rm-beams-response-f32
        rm-beams-extremes-f32
    move 0 to base
    move 0 to lb-supports
    if function-name = "loaded_beam_supports"
        compute lb-supports = ctor-val(1) end-compute
        move 1 to base
    end-if
    move ctor-val(base + 1) to lb-length
    compute loads-count = function integer(ctor-val(base + 2)) end-compute
    compute lb-count = loads-count end-compute
    perform varying q from 1 by 1 until q > loads-count
        compute at-pos = base + 3 + 5 * (q - 1) end-compute
        compute fn-load-kind(q) = ctor-val(at-pos) end-compute
        perform varying j from 1 by 1 until j > 4
            move ctor-val(at-pos + j) to fn-load-arg(q, j)
        end-perform
    end-perform
    set lb-loads to address of rm-fn-loads
    move call-val(1) to rm-fn-x
    move call-val(2) to rm-fn-e
    move call-val(3) to rm-fn-i
    if what-name = "extremes"
        move call-val(1) to rm-fn-e
        move call-val(2) to rm-fn-i
    end-if
    if f32-mode = 1
        move lb-length to lb4-length
        compute lb4-supports = lb-supports end-compute
        compute lb4-count = lb-count end-compute
        set lb4-loads to address of rm-fn-loads-f32
        perform varying q from 1 by 1 until q > loads-count
            move fn-load-kind(q) to fn4-load-kind(q)
            perform varying j from 1 by 1 until j > 4
                move fn-load-arg(q, j) to fn4-load-arg(q, j)
            end-perform
        end-perform
        move rm-fn-x to rm-fn-x-f32
        move rm-fn-e to rm-fn-e-f32
        move rm-fn-i to rm-fn-i-f32
    end-if
    if what-name = "at"
        if f32-mode = 0 perform rm-beams-loaded-at
        else perform rm-beams-loaded-at-f32 end-if
        move 4 to got-count
        if f32-mode = 0
            move resp-shear to got-val(1)
            move resp-moment to got-val(2)
            move resp-slope to got-val(3)
            move resp-defl to got-val(4)
        else
            move resp4-shear to got-val(1)
            move resp4-moment to got-val(2)
            move resp4-slope to got-val(3)
            move resp4-defl to got-val(4)
        end-if
    else
        if what-name = "extremes"
            if f32-mode = 0 perform rm-beams-loaded-extremes
            else perform rm-beams-loaded-extremes-f32 end-if
            move 4 to got-count
            if f32-mode = 0
                move ext-moment-value to got-val(1)
                move ext-moment-x to got-val(2)
                move ext-defl-value to got-val(3)
                move ext-defl-x to got-val(4)
            else
                move ext4-moment-value to got-val(1)
                move ext4-moment-x to got-val(2)
                move ext4-defl-value to got-val(3)
                move ext4-defl-x to got-val(4)
            end-if
        else
            if f32-mode = 0 perform rm-beams-loaded-reactions
            else perform rm-beams-loaded-reactions-f32 end-if
            move 4 to got-count
            if f32-mode = 0
                move react-force-a to got-val(1)
                move react-force-b to got-val(2)
                move react-moment-a to got-val(3)
                move react-moment-b to got-val(4)
            else
                move react4-force-a to got-val(1)
                move react4-force-b to got-val(2)
                move react4-moment-a to got-val(3)
                move react4-moment-b to got-val(4)
            end-if
        end-if
    end-if
    perform compare-row.
moving-row.
    perform split-args
    perform expected-values
    initialize rm-beams-moving-moment rm-beams-moving-moment-f32 rm-fn-axles
        rm-fn-spacings rm-fn-axles-f32 rm-fn-spacings-f32
    move 0 to base
    if function-name = "moving_max_moment_at" move 1 to base end-if
    move ctor-val(1) to rm-fn-length
    if base = 1 move ctor-val(2) to rm-fn-section end-if
    compute rm-fn-axle-count = function integer(ctor-val(base + 2)) end-compute
    compute rm-fn-spacing-count = function integer(ctor-val(base + 3)) end-compute
    perform varying q from 1 by 1 until q > rm-fn-axle-count
        move ctor-val(base + 3 + q) to fn-axle(q)
    end-perform
    perform varying q from 1 by 1 until q > rm-fn-spacing-count
        move ctor-val(base + 3 + rm-fn-axle-count + q) to fn-spacing(q)
    end-perform
    if f32-mode = 0
        if base = 1 perform rm-beams-moving-max-moment-at
        else perform rm-beams-moving-max-moment end-if
        move mv-value to got-val(1)
        move mv-section to got-val(2)
        move mv-front to got-val(3)
    else
        move rm-fn-length to rm-fn-length-f32
        move rm-fn-section to rm-fn-section-f32
        perform varying q from 1 by 1 until q > rm-fn-axle-count
            move fn-axle(q) to fn4-axle(q)
        end-perform
        perform varying q from 1 by 1 until q > rm-fn-spacing-count
            move fn-spacing(q) to fn4-spacing(q)
        end-perform
        if base = 1 perform rm-beams-moving-max-moment-at-f32
        else perform rm-beams-moving-max-moment-f32 end-if
        move mv4-value to got-val(1)
        move mv4-section to got-val(2)
        move mv4-front to got-val(3)
    end-if
    move 3 to got-count
    perform compare-row.
continuous-row.
    perform split-args
    perform expected-values
    initialize rm-fn-spans rm-fn-spans-f32 rm-fn-span-ends rm-fn-span-ends-f32
        rm-beams-response rm-beams-response-f32
    compute rm-fn-span-count = function integer(ctor-val(1)) end-compute
    perform varying q from 1 by 1 until q > rm-fn-span-count
        compute at-pos = 1 + 4 * (q - 1) end-compute
        move ctor-val(at-pos + 1) to fn-span-length(q)
        move ctor-val(at-pos + 2) to fn-span-w(q)
        move ctor-val(at-pos + 3) to fn-span-p(q)
        move ctor-val(at-pos + 4) to fn-span-a(q)
        move fn-span-length(q) to fn4-span-length(q)
        move fn-span-w(q) to fn4-span-w(q)
        move fn-span-p(q) to fn4-span-p(q)
        move fn-span-a(q) to fn4-span-a(q)
    end-perform
    if seen-index = 7
        compute at-pos = 2 + 4 * rm-fn-span-count end-compute
        compute rm-fn-span-index = function integer(ctor-val(at-pos)) end-compute
        move ctor-val(at-pos + 1) to rm-fn-x
        move ctor-val(at-pos + 2) to rm-fn-e
        move ctor-val(at-pos + 3) to rm-fn-i
        move rm-fn-x to rm-fn-x-f32
        move rm-fn-e to rm-fn-e-f32
        move rm-fn-i to rm-fn-i-f32
        if f32-mode = 0
            perform rm-beams-continuous-at
            move resp-shear to got-val(1)
            move resp-moment to got-val(2)
            move resp-slope to got-val(3)
            move resp-defl to got-val(4)
        else
            perform rm-beams-continuous-at-f32
            move resp4-shear to got-val(1)
            move resp4-moment to got-val(2)
            move resp4-slope to got-val(3)
            *> a negative zero in a float must not reach the compare as a large number
            if resp4-defl = 0
                move 0 to got-val(4)
            else
                move resp4-defl to got-val(4)
            end-if
        end-if
        move 4 to got-count
    else
        if f32-mode = 0
            perform rm-beams-continuous-span-ends
        else
            perform rm-beams-continuous-span-ends-f32
        end-if
        compute got-count = 4 * rm-fn-span-count end-compute
        perform varying q from 1 by 1 until q > rm-fn-span-count
            compute at-pos = 4 * (q - 1) end-compute
            if f32-mode = 0
                move fn-end-moment-left(q) to got-val(at-pos + 1)
                move fn-end-moment-right(q) to got-val(at-pos + 2)
                move fn-end-shear-left(q) to got-val(at-pos + 3)
                move fn-end-shear-right(q) to got-val(at-pos + 4)
            else
                move fn4-end-moment-left(q) to got-val(at-pos + 1)
                move fn4-end-moment-right(q) to got-val(at-pos + 2)
                move fn4-end-shear-left(q) to got-val(at-pos + 3)
                move fn4-end-shear-right(q) to got-val(at-pos + 4)
            end-if
        end-perform
    end-if
    perform compare-row.
compare-row.
    add 1 to count-rows end-add
    add 1 to seen(seen-index) end-add
    if is-error = 1
        add 1 to count-errors end-add
        if rm-fn-status = 0 perform failed end-if
        move spaces to error-kind error-field
        unstring function trim(column-text(5)) delimited by ":" into
            error-tag error-kind error-field end-unstring
        if error-kind = "InvalidInput"
            if rm-field(1:function length(function trim(error-field)))
                not = function trim(error-field)
                perform failed
            end-if
        end-if
    else
        if rm-fn-status not = 0 perform failed end-if
        if o-count not = got-count perform failed end-if
        perform varying j from 1 by 1 until j > o-count
            if scale-inf(j) = 0
                compute delta-value = function abs(got-val(j) - o-val(j)) end-compute
                compute tolerance-value = k-val * eps-val * scale-val(j) end-compute
                if delta-value > tolerance-value perform failed end-if
            end-if
        end-perform
    end-if.
parse-list.
    initialize work-values
    move 0 to work-count
    move 1 to list-pointer
    compute list-length = function length(function trim(list-text)) end-compute
    if function trim(list-text) = "-" or function trim(list-text) = spaces
        move 0 to list-length
    end-if
    perform until list-pointer > list-length
        move spaces to work-token
        unstring function trim(list-text) delimited by "," into work-token
            with pointer list-pointer end-unstring
        add 1 to work-count end-add
        if function trim(work-token) = "inf" move 1 to work-inf(work-count) end-if
        move work-token to input-number
        perform parse-number
        move parsed-number to work-val(work-count)
    end-perform.
parse-number.
    *> C strtod rounds correctly; NUMVAL does not, and a spacing of 1e-6 amplifies it.
    move spaces to mantissa-text
    string function trim(input-number) x"00" delimited by size into mantissa-text end-string
    call static "rm_cob_strtod" using by reference mantissa-text
        by reference parsed-number end-call.
failed.
    display "reference failed in " function trim(file-name) " after "
        count-rows " rows: " function trim(column-text(1)) " "
        function trim(column-text(2)) " case " function trim(column-text(3))
    end-display
    display "status " rm-fn-status " field " rm-field(1:32) end-display
    display "error " delta-value " tolerance " tolerance-value " at value " j end-display
    move 1 to return-code
    stop run.
copy "rm-functions-calls.cpy".
