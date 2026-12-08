# Worker notes demand-bcb2eab4d836404eb8bdb5f7137f6cac
- Goal: fix wheels.yml publish job, pins, docs/python-release.md, gate check; gate must be GREEN.
- Retained finding: gate.sh exits 1 at check_lints (ruff-baseline.toml pairs differ). Fix that first.
- 2026-12-08T19:16:23Z launcher: no commit for 60 s; 120 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-bcb2eab4d836404eb8bdb5f7137f6cac.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_wheels_publish.py.
- 2026-12-08T19:17:23Z launcher: no commit for 60 s; 180 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-bcb2eab4d836404eb8bdb5f7137f6cac.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_wheels_publish.py.
- 2026-12-08T19:18:23Z launcher: no commit for 60 s; 241 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-bcb2eab4d836404eb8bdb5f7137f6cac.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_wheels_publish.py.
- 2026-12-08T19:19:24Z launcher: no commit for 60 s; 301 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-bcb2eab4d836404eb8bdb5f7137f6cac.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_wheels_publish.py.
- 2026-12-08T19:20:24Z launcher: no commit for 60 s; 361 s elapsed. Files changed so far: docs/python.md, docs/worker-notes/demand-bcb2eab4d836404eb8bdb5f7137f6cac.md, python/README.md, python/pyproject.toml, python/tests/test_readme.py, tools/check_wheels_publish.py.
- gate exit 0 in background run; committing ISC004 fix
- stale test_workflow_builds_only rewritten for trusted publish; rerunning gate
