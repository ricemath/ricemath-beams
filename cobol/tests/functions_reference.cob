       >>source format free
*> Replays the rows of tests/fixtures/beams.tsv and beams_f32.tsv for the seven
*> functions that take tables: loaded_reactions, loaded_at, loaded_extremes,
*> moving_max_moment, moving_max_moment_at, continuous_span_ends, continuous_at.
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
01 exponent-text pic x(32).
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
procedure division.
    move "tests/fixtures/beams.tsv" to file-name
    move 0 to f32-mode
    compute eps-val = 2 ** -52 end-compute
    perform replay-file
    move "tests/fixtures/beams_f32.tsv" to file-name
    move 1 to f32-mode
    compute eps-val = 2 ** -23 end-compute
    perform replay-file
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
    compute lb-length = ctor-val(base + 1) end-compute
    compute loads-count = function integer(ctor-val(base + 2)) end-compute
    compute lb-count = loads-count end-compute
    perform varying q from 1 by 1 until q > loads-count
        compute at-pos = base + 3 + 5 * (q - 1) end-compute
        compute fn-load-kind(q) = ctor-val(at-pos) end-compute
        perform varying j from 1 by 1 until j > 4
            compute fn-load-arg(q, j) = ctor-val(at-pos + j) end-compute
        end-perform
    end-perform
    set lb-loads to address of rm-fn-loads
    compute rm-fn-x = call-val(1) end-compute
    compute rm-fn-e = call-val(2) end-compute
    compute rm-fn-i = call-val(3) end-compute
    if what-name = "extremes"
        compute rm-fn-e = call-val(1) end-compute
        compute rm-fn-i = call-val(2) end-compute
    end-if
    if f32-mode = 1
        compute lb4-length = lb-length end-compute
        compute lb4-supports = lb-supports end-compute
        compute lb4-count = lb-count end-compute
        set lb4-loads to address of rm-fn-loads-f32
        perform varying q from 1 by 1 until q > loads-count
            compute fn4-load-kind(q) = fn-load-kind(q) end-compute
            perform varying j from 1 by 1 until j > 4
                compute fn4-load-arg(q, j) = fn-load-arg(q, j) end-compute
            end-perform
        end-perform
        compute rm-fn-x-f32 = rm-fn-x end-compute
        compute rm-fn-e-f32 = rm-fn-e end-compute
        compute rm-fn-i-f32 = rm-fn-i end-compute
    end-if
    if what-name = "at"
        if f32-mode = 0 perform rm-beams-loaded-at
        else perform rm-beams-loaded-at-f32 end-if
        move 4 to got-count
        if f32-mode = 0
            compute got-val(1) = resp-shear end-compute
            compute got-val(2) = resp-moment end-compute
            compute got-val(3) = resp-slope end-compute
            compute got-val(4) = resp-defl end-compute
        else
            compute got-val(1) = resp4-shear end-compute
            compute got-val(2) = resp4-moment end-compute
            compute got-val(3) = resp4-slope end-compute
            compute got-val(4) = resp4-defl end-compute
        end-if
    else
        if what-name = "extremes"
            if f32-mode = 0 perform rm-beams-loaded-extremes
            else perform rm-beams-loaded-extremes-f32 end-if
            move 4 to got-count
            if f32-mode = 0
                compute got-val(1) = ext-moment-value end-compute
                compute got-val(2) = ext-moment-x end-compute
                compute got-val(3) = ext-defl-value end-compute
                compute got-val(4) = ext-defl-x end-compute
            else
                compute got-val(1) = ext4-moment-value end-compute
                compute got-val(2) = ext4-moment-x end-compute
                compute got-val(3) = ext4-defl-value end-compute
                compute got-val(4) = ext4-defl-x end-compute
            end-if
        else
            if f32-mode = 0 perform rm-beams-loaded-reactions
            else perform rm-beams-loaded-reactions-f32 end-if
            move 4 to got-count
            if f32-mode = 0
                compute got-val(1) = react-force-a end-compute
                compute got-val(2) = react-force-b end-compute
                compute got-val(3) = react-moment-a end-compute
                compute got-val(4) = react-moment-b end-compute
            else
                compute got-val(1) = react4-force-a end-compute
                compute got-val(2) = react4-force-b end-compute
                compute got-val(3) = react4-moment-a end-compute
                compute got-val(4) = react4-moment-b end-compute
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
    compute rm-fn-length = ctor-val(1) end-compute
    if base = 1 compute rm-fn-section = ctor-val(2) end-compute end-if
    compute rm-fn-axle-count = function integer(ctor-val(base + 2)) end-compute
    compute rm-fn-spacing-count = function integer(ctor-val(base + 3)) end-compute
    perform varying q from 1 by 1 until q > rm-fn-axle-count
        compute fn-axle(q) = ctor-val(base + 3 + q) end-compute
    end-perform
    perform varying q from 1 by 1 until q > rm-fn-spacing-count
        compute fn-spacing(q) = ctor-val(base + 3 + rm-fn-axle-count + q) end-compute
    end-perform
    if f32-mode = 0
        if base = 1 perform rm-beams-moving-max-moment-at
        else perform rm-beams-moving-max-moment end-if
        compute got-val(1) = mv-value end-compute
        compute got-val(2) = mv-section end-compute
        compute got-val(3) = mv-front end-compute
    else
        compute rm-fn-length-f32 = rm-fn-length end-compute
        compute rm-fn-section-f32 = rm-fn-section end-compute
        perform varying q from 1 by 1 until q > rm-fn-axle-count
            compute fn4-axle(q) = fn-axle(q) end-compute
        end-perform
        perform varying q from 1 by 1 until q > rm-fn-spacing-count
            compute fn4-spacing(q) = fn-spacing(q) end-compute
        end-perform
        if base = 1 perform rm-beams-moving-max-moment-at-f32
        else perform rm-beams-moving-max-moment-f32 end-if
        compute got-val(1) = mv4-value end-compute
        compute got-val(2) = mv4-section end-compute
        compute got-val(3) = mv4-front end-compute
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
        compute fn-span-length(q) = ctor-val(at-pos + 1) end-compute
        compute fn-span-w(q) = ctor-val(at-pos + 2) end-compute
        compute fn-span-p(q) = ctor-val(at-pos + 3) end-compute
        compute fn-span-a(q) = ctor-val(at-pos + 4) end-compute
        compute fn4-span-length(q) = fn-span-length(q) end-compute
        compute fn4-span-w(q) = fn-span-w(q) end-compute
        compute fn4-span-p(q) = fn-span-p(q) end-compute
        compute fn4-span-a(q) = fn-span-a(q) end-compute
    end-perform
    if seen-index = 7
        compute at-pos = 2 + 4 * rm-fn-span-count end-compute
        compute rm-fn-span-index = function integer(ctor-val(at-pos)) end-compute
        compute rm-fn-x = ctor-val(at-pos + 1) end-compute
        compute rm-fn-e = ctor-val(at-pos + 2) end-compute
        compute rm-fn-i = ctor-val(at-pos + 3) end-compute
        compute rm-fn-x-f32 = rm-fn-x end-compute
        compute rm-fn-e-f32 = rm-fn-e end-compute
        compute rm-fn-i-f32 = rm-fn-i end-compute
        if f32-mode = 0
            perform rm-beams-continuous-at
            compute got-val(1) = resp-shear end-compute
            compute got-val(2) = resp-moment end-compute
            compute got-val(3) = resp-slope end-compute
            compute got-val(4) = resp-defl end-compute
        else
            perform rm-beams-continuous-at-f32
            compute got-val(1) = resp4-shear end-compute
            compute got-val(2) = resp4-moment end-compute
            compute got-val(3) = resp4-slope end-compute
            compute got-val(4) = resp4-defl end-compute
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
                compute got-val(at-pos + 1) = fn-end-moment-left(q) end-compute
                compute got-val(at-pos + 2) = fn-end-moment-right(q) end-compute
                compute got-val(at-pos + 3) = fn-end-shear-left(q) end-compute
                compute got-val(at-pos + 4) = fn-end-shear-right(q) end-compute
            else
                compute got-val(at-pos + 1) = fn4-end-moment-left(q) end-compute
                compute got-val(at-pos + 2) = fn4-end-moment-right(q) end-compute
                compute got-val(at-pos + 3) = fn4-end-shear-left(q) end-compute
                compute got-val(at-pos + 4) = fn4-end-shear-right(q) end-compute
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
        if function trim(work-token) = "inf"
            move 1 to work-inf(work-count)
        else
            move work-token to input-number
            perform parse-number
            compute work-val(work-count) = parsed-number end-compute
        end-if
    end-perform.
parse-number.
    *> NUMVAL has a finite decimal capacity; retain more than double precision,
    *> and keep the exponent when the oracle supplies a long mantissa.
    inspect input-number converting "e" to "E"
    move spaces to mantissa-text exponent-text
    unstring input-number delimited by "E" into mantissa-text exponent-text end-unstring
    if exponent-text = spaces
        compute parsed-number = function numval-f(mantissa-text(1:30)) end-compute
    else
        compute parsed-number = function numval-f(
            function concatenate(function trim(mantissa-text(1:30)), "E",
                function trim(exponent-text))) end-compute
    end-if.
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
