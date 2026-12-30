       >>source format free
*> A 6 m beam on two simple supports with a 10 kN point load 2 m from the left end.
identification division.
program-id. loaded-example.
data division.
working-storage section.
copy "rm-types.cpy".
copy "rm-functions.cpy".
01 shown pic -(5)9.99.
procedure division.
    move 6 to lb-length
    move 0 to lb-supports
    move 1 to lb-count
    set lb-loads to address of rm-fn-loads
    move 0 to fn-load-kind(1)
    move 2 to fn-load-arg(1, 1)
    move 10 to fn-load-arg(1, 2)
    perform rm-beams-loaded-reactions
    if rm-fn-status not = 0 move 1 to return-code stop run end-if
    compute shown rounded = react-force-a end-compute
    display "reaction at the left end:  " shown " kN" end-display
    compute shown rounded = react-force-b end-compute
    display "reaction at the right end: " shown " kN" end-display
    move 3 to rm-fn-x
    move 200 to rm-fn-e
    move 3 to rm-fn-i
    perform rm-beams-loaded-at
    if rm-fn-status not = 0 move 1 to return-code stop run end-if
    compute shown rounded = resp-moment end-compute
    display "moment at 3 m:             " shown " kN m" end-display
    *> A beam of length 0 is not valid. The status is not 0 and rm-field names the input.
    move 0 to lb-length
    perform rm-beams-loaded-reactions
    if rm-fn-status = 0 move 1 to return-code stop run end-if
    inspect rm-field converting x"00" to space
    inspect rm-reason converting x"00" to space
    display "error: " function trim(rm-field) ": " function trim(rm-reason) end-display
    goback.
copy "rm-functions-calls.cpy".
