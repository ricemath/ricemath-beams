Resolve the merge conflict in capi/tests/smoke.c while retaining both branches’ checks.
Inspect repository rules and declared gate before editing.
Run focused C checks, then tools/gate.sh, and report any remaining limits.
Do not modify git metadata; the launcher records the resolved tree.
Compared all CHECK/GOOD calls across the conflict: identical coverage; retained finer helper splits and the branch macro lint fix. Running focused C validation next.
