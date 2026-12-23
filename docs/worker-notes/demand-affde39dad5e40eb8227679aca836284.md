I will inspect the merged Python and R uncertainty implementation and the refurb post-check failure.
I will preserve the work packet scope and existing plain-number behavior.
I will fix concrete defects, run focused checks, and finish with the declared project gate.
Refurb runs normally: no Python binding findings; 15 findings are confined to existing generator code. The gate is running. I found a short end-moment input-name list in uncertain search and will test the warning name before correcting it.
The candidate end-moment warning test reaches a C kind explicitly unsupported for uncertain extremes, so I removed that speculative test without changing behavior. All 12 existing Python uncertainty tests pass; refurb python exits 0 without findings. Existing generator lint findings are outside the changed binding implementation.
Two failing regressions showed that uncertain fields inside SpanLoad and StiffnessSpan batch records did not receive the required clear type error. I extended the existing rejected-argument scanner to these two record types, preserving the numeric path; focused tests, ruff, formatting and refurb are being checked.
