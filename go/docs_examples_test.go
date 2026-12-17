package beams

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var readmePair = regexp.MustCompile("```go\n((?:[^`]|`[^`])*?)\n```\n\n```text\n((?:[^`]|`[^`])*?)\n```")

// Given go/README.md, when each Go example runs, then its output equals the text block after it.
func TestDocsReadmeExamplesRun(t *testing.T) {
	pairs := readmePair.FindAllStringSubmatch(packageFile(t, "README.md"), -1)
	if len(pairs) < 30 {
		t.Fatalf("README.md: %d checked examples, want at least 30", len(pairs))
	}
	for n, pair := range pairs {
		code, want := pair[1], pair[2]
		if !strings.HasPrefix(code, "package main\n") {
			code = "package main\n\nimport (\n\t\"fmt\"\n\n\tbeams \"ricemath.com/beams\"\n)\n\nfunc main() {\n" +
				"\t" + strings.ReplaceAll(code, "\n", "\n\t") + "\n}\n"
		}
		t.Run(strings.Split(pair[1], "\n")[0], func(t *testing.T) {
			t.Parallel()
			dir, err := os.MkdirTemp(".", "_docrun")
			if err != nil {
				t.Fatal(err)
			}
			t.Cleanup(func() {
				if rmErr := os.RemoveAll(dir); rmErr != nil {
					t.Errorf("remove %s: %v", dir, rmErr)
				}
			})
			if err = os.WriteFile(filepath.Join(dir, "main.go"), []byte(code), 0o600); err != nil {
				t.Fatal(err)
			}
			cmd := exec.Command("go", "run", ".")
			cmd.Dir = dir
			out, err := cmd.CombinedOutput()
			if err != nil {
				t.Fatalf("example %d does not run: %v\n%s", n+1, err, out)
			}
			if got := strings.TrimRight(string(out), "\n"); got != want {
				t.Errorf("example %d: got %q, want %q", n+1, got, want)
			}
		})
	}
}
