I will inspect the merged notice changes and identify the reported Go mismatch.
I will update only scoped license copies or generation logic needed to align package notices.
I will run focused Go and notice checks rather than the long full gate.
The notice generator's focused --check passes; cargo tree includes libm, whose MIT text is present.
The retained failure is only the unchanged go/NOTICE copy; I synced it and will run Go plus generator checks.
