package stability

import (
	"go/ast"
	"go/parser"
	"go/token"
	"os"
	"regexp"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T) string {
	t.Helper()
	data, err := repoFile(t, "docs/go.md"), error(nil)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

func goDocBlocks(doc, language string) []string {
	pattern := regexp.MustCompile("(?m)^```" + language + "\n([\\s\\S]*?)^```(?:\n|$)")
	matches := pattern.FindAllStringSubmatch(doc, -1)
	blocks := make([]string, 0, len(matches))
	for _, match := range matches {
		blocks = append(blocks, match[1])
	}
	return blocks
}

// Given marked examples, when documentation is checked, then code and output agree exactly.
func TestDocsGoHoldsTheExample(t *testing.T) {
	doc := readGoDoc(t)
	data, err := os.ReadFile("example_test.go")
	if err != nil {
		t.Fatal(err)
	}
	source := string(data)
	blocks := goDocBlocks(doc, "go")
	marked := regexp.MustCompile(`(?m)^\t// docs:start\n([\s\S]*?)^\t// docs:end\n\n\t// Output:\n([\s\S]*?)^}`)
	matches := marked.FindAllStringSubmatch(source, -1)
	if len(matches) != 2 {
		t.Fatalf("example_test.go: got %d marked examples, want 2", len(matches))
	}
	var output strings.Builder
	for _, match := range matches {
		var code strings.Builder
		for _, line := range strings.SplitAfter(match[1], "\n") {
			code.WriteString(strings.TrimPrefix(line, "\t"))
		}
		found := false
		for _, block := range blocks {
			found = found || block == code.String()
		}
		if !found {
			t.Errorf("docs/go.md: missing exact go block:\n%s", code.String())
		}
		for _, line := range strings.Split(strings.TrimSuffix(match[2], "\n"), "\n") {
			output.WriteString(strings.TrimPrefix(line, "\t// "))
			output.WriteByte('\n')
		}
	}
	marker := "<!-- expected output of go/example_test.go -->\n"
	_, after, ok := strings.Cut(doc, marker)
	if !ok || strings.Count(doc, marker) != 1 {
		t.Fatal("docs/go.md: expected exactly one output marker")
	}
	text := goDocBlocks(after, "text")
	if len(text) != 1 {
		t.Fatal("docs/go.md: expected exactly one text block after output marker")
	}
	want, got := strings.Split(output.String(), "\n"), strings.Split(text[0], "\n")
	for i := 0; i < len(want) || i < len(got); i++ {
		if i >= len(want) || i >= len(got) {
			t.Fatalf("docs/go.md: output line %d: line count differs", i+1)
		}
		if got[i] != want[i] {
			t.Errorf("docs/go.md: output line %d: got %q, want %q", i+1, got[i], want[i])
		}
	}
}

// Given the existing Rust-to-Go map, when documentation is checked, then every API name appears.
func TestDocsGoNamesEveryFunction(t *testing.T) {
	doc := readGoDoc(t)
	file, err := parser.ParseFile(token.NewFileSet(), "torsional_test.go", nil, 0)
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
			pair, ok := node.(*ast.KeyValueExpr)
			if !ok {
				return true
			}
			indexed, ok := pair.Value.(*ast.IndexExpr)
			if !ok {
				return true
			}
			name, ok := indexed.X.(*ast.Ident)
			if ok {
				count++
				if !strings.Contains(doc, "`"+name.Name+"`") {
					t.Errorf("docs/go.md: missing function %s", name.Name)
				}
			}
			return true
		})
	}
	if count != 40 {
		t.Fatalf("Rust-to-Go map: got %d functions, want 40", count)
	}
}
