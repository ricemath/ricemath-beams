package beams

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"regexp"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	return string(repoFile(t, path))
}

func docsBlock(t *testing.T, doc, marker, language string) string {
	t.Helper()
	_, rest, ok := strings.Cut(doc, marker+"\n```"+language+"\n")
	if !ok {
		t.Fatalf("docs/go.md: missing %s %s block", marker, language)
	}
	block, _, ok := strings.Cut(rest, "\n```")
	if !ok {
		t.Fatal("docs/go.md: unclosed block")
	}
	return block
}

// Given marked examples, when read, then the document holds their code and output exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := docsRead(t, "docs/go.md")
	source := docsRead(t, "go/example_test.go")
	parts := strings.Split(source, "\t// docs:start\n")
	if len(parts) != 3 {
		t.Fatalf("example_test.go: got %d marked examples, want 2", len(parts)-1)
	}
	var outputs []string
	for _, part := range parts[1:] {
		code, rest, ok := strings.Cut(part, "\t// docs:end\n")
		if !ok {
			t.Fatal("example_test.go: missing docs:end")
		}
		code = strings.TrimSuffix(strings.TrimPrefix(strings.ReplaceAll(code, "\n\t", "\n"), "\t"), "\n")
		if !strings.Contains(doc, "```go\n"+code+"\n```") {
			t.Errorf("docs/go.md: missing exact go block beginning %q", strings.Split(code, "\n")[0])
		}
		_, output, ok := strings.Cut(rest, "\t// Output:\n")
		if !ok {
			t.Fatal("example_test.go: missing Output")
		}
		for line := range strings.SplitSeq(output, "\n") {
			if !strings.HasPrefix(line, "\t// ") {
				break
			}
			outputs = append(outputs, strings.TrimPrefix(line, "\t// "))
		}
	}
	got := docsBlock(t, doc, "<!-- expected output of go/example_test.go -->", "text")
	lines := strings.Split(got, "\n")
	if len(lines) != len(outputs) {
		t.Fatalf("docs/go.md: output has %d lines, want %d", len(lines), len(outputs))
	}
	for i, want := range outputs {
		if lines[i] != want {
			t.Errorf("docs/go.md: output line %d: got %q, want %q", i+1, lines[i], want)
		}
	}
}

// Given the Rust-to-Go function map, when read, then every mapped function is named in the document.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := docsRead(t, "docs/go.md")
	file, err := parser.ParseFile(token.NewFileSet(), "simple_moments_part7_test.go", nil, 0)
	if err != nil {
		t.Fatal(err)
	}
	count := 0
	for _, decl := range file.Decls {
		fn, ok := decl.(*ast.FuncDecl)
		if !ok || fn.Name.Name != "TestEveryRustFunctionHasAGoFunction" {
			continue
		}
		ast.Inspect(fn.Body, func(node ast.Node) bool {
			entry, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			port, ok := entry.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := port.X.(*ast.Ident)
			if ok {
				count++
				if !strings.Contains(doc, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing function %s", name.Name)
				}
			}
			return true
		})
	}
	if count != 12 {
		t.Fatalf("function map has %d entries, want 12", count)
	}
}

// readmeSections lists the sections of go/README.md in order.
var readmeSections = []string{
	"# beams, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types",
	"## Accuracy", "## Release notes", "## Help", "## Technical notes",
}

func packageFile(t *testing.T, name string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

// docsOutputLines returns the lines of the Output comment that follows text.
func docsOutputLines(text string) []string {
	var want []string
	for line := range strings.SplitSeq(text, "\n") {
		if !strings.HasPrefix(line, "\t// ") {
			break
		}
		want = append(want, strings.TrimPrefix(line, "\t// "))
	}
	return want
}

// Given go/README.md, when read, then it has the sections in order.
func TestDocsReadmeSectionsInOrder(t *testing.T) {
	readme := packageFile(t, "README.md")
	pos := 0
	for _, heading := range readmeSections {
		i := strings.Index("\n"+readme[pos:], "\n"+heading+"\n")
		if i < 0 {
			t.Fatalf("README.md: section %q missing or out of order", heading)
		}
		pos += i + len(heading)
	}
}

// Given go/README.md and example_test.go, when read, then the example and the output are the same.
func TestDocsReadmeHoldsTheExample(t *testing.T) {
	readme := packageFile(t, "README.md")
	source := packageFile(t, "example_test.go")
	_, part, ok := strings.Cut(source, "\t// docs:start\n")
	if !ok {
		t.Fatal("example_test.go: no marked example")
	}
	code, rest, ok := strings.Cut(part, "\t// docs:end\n")
	if !ok {
		t.Fatal("example_test.go: missing docs:end")
	}
	code = strings.TrimSuffix(code, "\n")
	_, goBlock, ok := strings.Cut(readme, "```go\npackage main\n")
	if !ok {
		t.Fatal("README.md: no complete go program")
	}
	goBlock = "package main\n" + goBlock
	goBlock, _, _ = strings.Cut(goBlock, "\n```")
	if !strings.HasPrefix(goBlock, "package main\n") || !strings.Contains(goBlock, "\nfunc main() {\n") {
		t.Error("README.md: go block is not a complete program")
	}
	if !strings.Contains(goBlock, "\nfunc main() {\n"+code+"\n}") {
		t.Error("README.md: go block does not hold the first marked example")
	}
	_, output, ok := strings.Cut(rest, "\t// Output:\n")
	if !ok {
		t.Fatal("example_test.go: missing Output")
	}
	want := docsOutputLines(output)
	_, textBlock, ok := strings.Cut(readme, "```text\n")
	if !ok {
		t.Fatal("README.md: no text block")
	}
	textBlock, _, _ = strings.Cut(textBlock, "\n```")
	got := strings.Split(textBlock, "\n")
	if len(got) != len(want) {
		t.Fatalf("README.md: output has %d lines, want %d", len(got), len(want))
	}
	for i := range want {
		if got[i] != want[i] {
			t.Errorf("README.md: output line %d: got %q, want %q", i+1, got[i], want[i])
		}
	}
}

var markdownLink = regexp.MustCompile(`\]\(([^)\s]+)\)`)

// Given the markdown files of go/, when read, then each link is a file in go/ or starts with https://.
func TestDocsLinks(t *testing.T) {
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, m := range markdownLink.FindAllStringSubmatch(packageFile(t, name), -1) {
			link, _, _ := strings.Cut(m[1], "#")
			if strings.HasPrefix(link, "https://") || (link == "" && strings.HasPrefix(m[1], "#")) {
				continue
			}
			if _, err := os.Stat(link); link == "" || err != nil {
				t.Errorf("%s: link %q is not https:// and not a file in go/", name, m[1])
			}
		}
	}
}

// Given go/CHANGELOG.md, when read, then its top version is Version and it names the tag form.
func TestDocsChangelogTopVersion(t *testing.T) {
	text := packageFile(t, "CHANGELOG.md")
	m := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(text)
	if m == nil {
		t.Fatal("CHANGELOG.md: no version entry")
	}
	if m[1] != Version {
		t.Errorf("CHANGELOG.md: top version %q, want %q", m[1], Version)
	}
	if !strings.Contains(text, "go/v<version>") {
		t.Error("CHANGELOG.md: tag form go/v<version> missing")
	}
}

// Given the files of go/, when read, then none holds a replace line for this module.
func TestDocsNoReplaceLine(t *testing.T) {
	banned := []string{"replace " + "ricemath.com/beams", "github.com/ricemath/" + "ricemath-beams-rust/go"}
	here := os.DirFS(".")
	err := fs.WalkDir(here, ".", func(path string, d fs.DirEntry, err error) error {
		if err != nil || d.IsDir() {
			return err
		}
		b, err := fs.ReadFile(here, path)
		if err != nil {
			return err
		}
		for _, text := range banned {
			if strings.Contains(string(b), text) {
				t.Errorf("%s: holds %q", path, text)
			}
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
