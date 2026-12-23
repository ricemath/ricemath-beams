import re
p = ".github/workflows/platform-wheels.yml"
t = open(p).read()
a = t.index("  # The source package: build it")
b = t.index("  # Kind ctypes: a pure Python package")
block = t[a:b]
t = t[:a] + t[b:]
n = t.index("  native:\n")
t = t[:n] + block + t[n:]
open(p, "w").write(t)
