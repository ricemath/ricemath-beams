Plan: add cargo fetch --locked + toolchain step before csharp/pack.sh in nuget.yml jobs; add workflow check test under tests/.
Edited nuget.yml (toolchain + cargo fetch in package job); wrote tests/workflow_offline_fetch.rs; running it.
Last: nuget.yml fixed, 4 tests pass, committed. Gate not run here (refused in this session).
