package beams

import (
	"bytes"
	"os"
	"path/filepath"
	"testing"
)

var licenseNames = []string{"LICENSE-MIT", "LICENSE-APACHE", "NOTICE"}

// TestLicenseFilesPresent checks that each license file is in the module folder and is not empty.
func TestLicenseFilesPresent(t *testing.T) {
	for _, name := range licenseNames {
		b, err := os.ReadFile(filepath.Clean(name))
		if err != nil {
			t.Errorf("%s: %v", name, err)
			continue
		}
		if len(b) == 0 {
			t.Errorf("%s: file is empty", name)
		}
	}
}

// TestLicenseFilesEqualRoot checks that each copy equals the file at the repository root.
func TestLicenseFilesEqualRoot(t *testing.T) {
	for _, name := range licenseNames {
		name := name
		t.Run(name, func(t *testing.T) {
			root := repoFile(t, name)
			got, err := os.ReadFile(filepath.Clean(name))
			if err != nil {
				t.Fatalf("%s: %v", name, err)
			}
			if !bytes.Equal(got, root) {
				t.Errorf("go/%s differs from the root file %s", name, name)
			}
		})
	}
}
