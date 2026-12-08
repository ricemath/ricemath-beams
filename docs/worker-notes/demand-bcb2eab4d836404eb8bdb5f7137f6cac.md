# Worker notes demand-bcb2eab4d836404eb8bdb5f7137f6cac
- Goal: fix wheels.yml publish job, pins, docs/python-release.md, gate check; gate must be GREEN.
- Retained finding: gate.sh exits 1 at check_lints (ruff-baseline.toml pairs differ). Fix that first.
