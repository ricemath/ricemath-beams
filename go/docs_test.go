package beams

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"strings"
	"testing"
)

func docsRead(t *testing.T, path string) string {
	t.Helper()
	b, err := fs.ReadFile(os.DirFS(".."), path)
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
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
