package stability

import (
	"go/ast"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

func readGoDoc(t *testing.T) string {
	t.Helper()
	data := repoFile(t, "docs/go.md")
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
	marked := regexp.MustCompile(`(?m)^\t// docs:start\n([\s\S]*?)^\t// docs:end\n\n\t// Output:\n([\s\S]*?)(?m:^)}`)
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

func readModuleFile(t *testing.T, name string) string {
	t.Helper()
	data, err := fs.ReadFile(os.DirFS("."), name)
	if err != nil {
		t.Fatal(err)
	}
	return string(data)
}

// firstMarkedExample returns the code and output lines of the first marked example.
func firstMarkedExample(t *testing.T) (code, output string) {
	t.Helper()
	source := readModuleFile(t, "example_test.go")
	marked := regexp.MustCompile(`(?m)^\t// docs:start\n([\s\S]*?)^\t// docs:end\n\n\t// Output:\n([\s\S]*?)(?m:^)}`)
	match := marked.FindStringSubmatch(source)
	if match == nil {
		t.Fatal("example_test.go: no marked example")
	}
	var c, o strings.Builder
	for _, line := range strings.SplitAfter(match[1], "\n") {
		c.WriteString(strings.TrimPrefix(line, "\t"))
	}
	for _, line := range strings.Split(strings.TrimSuffix(match[2], "\n"), "\n") {
		o.WriteString(strings.TrimPrefix(line, "\t// "))
		o.WriteByte('\n')
	}
	return c.String(), o.String()
}

// Given go/README.md, when the headings are read, then the sections are in order.
func TestModuleReadmeHasSectionsInOrder(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	want := []string{"# stability", "## Install", "## Example", "## Functions", "## Errors", "## Accuracy", "## Versions", "## Documentation", "## Licence"}
	var got []string
	for _, line := range strings.Split(readme, "\n") {
		if strings.HasPrefix(line, "# ") || strings.HasPrefix(line, "## ") {
			got = append(got, line)
		}
	}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("go/README.md: headings %q, want %q", got, want)
	}
	if !strings.Contains(readme, "[![Go Reference](https://pkg.go.dev/badge/ricemath.com/stability.svg)](https://pkg.go.dev/ricemath.com/stability)") {
		t.Error("go/README.md: badge missing")
	}
}

// Given go/README.md, when the example is compared, then code and output equal the first marked example.
func TestModuleReadmeHoldsTheExample(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	wantCode, wantOutput := firstMarkedExample(t)
	goBlocks := goDocBlocks(readme, "go")
	if len(goBlocks) != 1 {
		t.Fatalf("go/README.md: got %d go blocks, want 1", len(goBlocks))
	}
	_, body, ok := strings.Cut(goBlocks[0], "func main() {\n")
	if !ok {
		t.Fatal("go/README.md: no func main")
	}
	body = strings.TrimSuffix(body, "}\n")
	var code strings.Builder
	for _, line := range strings.SplitAfter(body, "\n") {
		code.WriteString(strings.TrimPrefix(line, "\t"))
	}
	if code.String() != wantCode {
		t.Errorf("go/README.md: go block differs:\n%s\nwant:\n%s", code.String(), wantCode)
	}
	textBlocks := goDocBlocks(readme, "text")
	if len(textBlocks) != 1 {
		t.Fatalf("go/README.md: got %d text blocks, want 1", len(textBlocks))
	}
	want, got := strings.Split(wantOutput, "\n"), strings.Split(textBlocks[0], "\n")
	for i := 0; i < len(want) || i < len(got); i++ {
		if i >= len(want) || i >= len(got) {
			t.Fatalf("go/README.md: output line %d: line count differs", i+1)
		}
		if got[i] != want[i] {
			t.Errorf("go/README.md: output line %d: got %q, want %q", i+1, got[i], want[i])
		}
	}
}

// Given the module documents, when links are read, then each is relative to a file in go/ or is https.
func TestModuleDocumentLinks(t *testing.T) {
	link := regexp.MustCompile(`\]\(([^)\s]+)\)`)
	for _, name := range []string{"README.md", "INSTALL.md", "CONTRIBUTING.md"} {
		for _, match := range link.FindAllStringSubmatch(readModuleFile(t, name), -1) {
			target := match[1]
			if strings.HasPrefix(target, "https://") {
				continue
			}
			if strings.Contains(target, "://") || strings.HasPrefix(target, "/") || strings.HasPrefix(target, "..") {
				t.Errorf("go/%s: link %q is not allowed", name, target)
				continue
			}
			if _, err := os.Stat(target); err != nil {
				t.Errorf("go/%s: link %q: %v", name, target, err)
			}
		}
	}
}

// Given go/CHANGELOG.md, when the top version is read, then it equals Version and the tag form is named.
func TestModuleChangelogTopVersion(t *testing.T) {
	log := readModuleFile(t, "CHANGELOG.md")
	top := regexp.MustCompile(`(?m)^## \[([^\]]+)\]`).FindStringSubmatch(log)
	if len(top) < 2 || top[1] != Version {
		t.Fatalf("go/CHANGELOG.md: top version %v, want %q", top, Version)
	}
	if !strings.Contains(log, "`go/v"+Version+"`") && !strings.Contains(log, "`go/v<version>`") {
		t.Error("go/CHANGELOG.md: tag form go/v<version> missing")
	}
}

// Given the files in go/, when they are read, then none names a replace line for this module.
func TestModuleFilesHaveNoReplaceLine(t *testing.T) {
	modulePath := "ricemath.com/" + "stability"
	oldPath := "github.com/ricemath/ricemath-stability" + "-rust/go"
	replace := regexp.MustCompile(`(?m)^\s*replace\s+` + regexp.QuoteMeta(modulePath) + `\b`)
	err := filepath.WalkDir(".", func(path string, entry fs.DirEntry, err error) error {
		if err != nil || entry.IsDir() {
			return err
		}
		data, err := fs.ReadFile(os.DirFS("."), path)
		if err != nil {
			return err
		}
		if replace.Match(data) || strings.Contains(string(data), oldPath) {
			t.Errorf("%s: replace line or old module path", path)
		}
		return nil
	})
	if err != nil {
		t.Fatal(err)
	}
}
