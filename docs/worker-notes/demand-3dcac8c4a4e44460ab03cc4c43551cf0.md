Implement the MATLAB two-output error form and native fixture replay.
Read repository rules and current binding before making changes.
Write error tests first, then update the gateway and generator only where required by the authorized extension.
Run focused Octave tests and the declared gate; record replay counts and timing.
Error tests written first; gateway currently throws and wrappers expose one output. Native replay needs detail columns and remaining fixture families.
Initial error test fails on unsupported second output as expected. Implemented caller-owned C error marshaling and generated two-output wrappers.
