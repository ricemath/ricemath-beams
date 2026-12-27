Plan: ci.yml gate job gets the image by digest, fetch-depth 0, safe.directory step; tool installs removed.
gate-setup.sh keeps only cargo fetch loop; prerequisites mjs tests changed to rules. release.yml has no job that runs tools/gate.sh (check job does not), so it is unchanged.
