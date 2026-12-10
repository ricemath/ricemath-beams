package beams

import (
	"io/fs"
	"os"
	"path/filepath"
	"testing"
)

// repoPath returns the path of rel, a path from the repository root. When the file
// or folder is missing, it fails (RICEMATH_REPO_TESTS=1) or skips the test.
func repoPath(t *testing.T, rel string) string {
	t.Helper()
	p := filepath.Join("..", filepath.FromSlash(rel))
	if _, err := os.Stat(p); err != nil {
		if os.Getenv("RICEMATH_REPO_TESTS") == "1" {
			t.Fatalf("%s: %v", rel, err)
		}
		t.Skipf("%s: not in a clone of the repository", rel)
	}
	return p
}

// repoFile reads the file rel of the repository.
func repoFile(t *testing.T, rel string) []byte {
	t.Helper()
	b, err := os.ReadFile(repoPath(t, rel))
	if err != nil {
		t.Fatal(err)
	}
	return b
}

// repoDir returns the folder rel of the repository as a file system.
func repoDir(t *testing.T, rel string) fs.FS {
	t.Helper()
	return os.DirFS(repoPath(t, rel))
}
