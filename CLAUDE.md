# Guidance for Claude in this repository

Read [AGENTS.md](AGENTS.md) first. It holds the source denylist, the fixture rule, the one-file-set-per-row
rule and the citation rule. They apply to every task here and override convenience.

Short form: never type a fixture value; never read the source of another beam or finite element library
(`pycba` included), Numerical Recipes, other GPL, AGPL or LGPL code, or Boost source; keep the sign rules of
`PLAN.md`; a function row edits only its own module, test and spec files; put a new file in a folder, never in
the repository root; never write a citation locator you did not read; do not publish or push; keep
`tools/gate.sh` green (`GATE GREEN`).
