I will update the crates.io release workflow to use the organization token.
I will first add a failing regression check for token placement, preserving existing release checks.
I will limit product changes to the release workflow and its test, then run the focused check and tools/gate.sh offline.
