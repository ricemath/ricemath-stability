package stability

import (
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// Given go/README.md, when the headings are read, then the sections are in order.
func TestModuleReadmeHasSectionsInOrder(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	want := []string{"# stability, for Go", "## Install", "## Quick start", "## Functions", "## Errors", "## Number types", "## Accuracy", "## Release notes", "## Help", "## Technical notes"}
	var got []string
	for _, line := range strings.Split(readme, "\n") {
		if strings.HasPrefix(line, "# ") || strings.HasPrefix(line, "## ") {
			got = append(got, line)
		}
	}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("go/README.md: headings %q, want %q", got, want)
	}
	if !strings.Contains(readme, "<!-- user-page -->") {
		t.Error("go/README.md: user-page line missing")
	}
}

// fence is a fenced code block of a page, with the indent removed.
type fence struct {
	lang, text string
	start, end int
}

// fences lists the fenced code blocks of a page; a block may sit inside a list item.
func fences(doc string) []fence {
	var out []fence
	var cur *fence
	indent := 0
	for n, line := range strings.Split(doc, "\n") {
		trimmed := strings.TrimLeft(line, " ")
		switch {
		case cur == nil && strings.HasPrefix(trimmed, "```"):
			indent = len(line) - len(trimmed)
			cur = &fence{lang: strings.TrimPrefix(trimmed, "```"), start: n}
		case cur != nil && trimmed == "```":
			cur.end = n
			out = append(out, *cur)
			cur = nil
		case cur != nil:
			cur.text += strings.TrimPrefix(line, strings.Repeat(" ", indent)) + "\n"
		}
	}
	return out
}

// examplePairs returns each block of the language that a text block follows at once.
func examplePairs(doc, language string) [][2]string {
	lines := strings.Split(doc, "\n")
	blocks := fences(doc)
	var pairs [][2]string
	for i := 0; i+1 < len(blocks); i++ {
		code, next := blocks[i], blocks[i+1]
		if code.lang != language || next.lang != "text" {
			continue
		}
		gap := strings.TrimSpace(strings.Join(lines[code.end+1:next.start], "\n"))
		if gap == "" {
			pairs = append(pairs, [2]string{code.text, next.text})
		}
	}
	return pairs
}

// runGo runs the source as a main package of a scratch module that uses this module, and gives its output.
func runGo(t *testing.T, source string) string {
	t.Helper()
	here, err := os.Getwd()
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	mod := "module example\n\ngo 1.24\n\nrequire ricemath.com/stability v0.0.0\n\nreplace ricemath.com/stability => " + here + "\n"
	for name, text := range map[string]string{"go.mod": mod, "main.go": source} {
		if err := os.WriteFile(filepath.Join(dir, name), []byte(text), 0o600); err != nil {
			t.Fatal(err)
		}
	}
	goTool, err := exec.LookPath("go")
	if err != nil {
		t.Fatal(err)
	}
	cmd := exec.Command(goTool, "run", ".")
	cmd.Dir = dir
	cmd.Env = append(os.Environ(), "GOWORK=off", "GOFLAGS=-mod=mod", "GOPROXY=off", "CGO_ENABLED=0")
	output, err := cmd.CombinedOutput()
	if err != nil {
		t.Fatalf("go run failed: %v\n%s\nsource:\n%s", err, output, source)
	}
	return string(output)
}

// Given go/README.md, when each example is run, then its output equals the block after it.
func TestModuleReadmeExamples(t *testing.T) {
	var snippets, wants []string
	programs := 0
	for _, pair := range examplePairs(readModuleFile(t, "README.md"), "go") {
		if strings.HasPrefix(pair[0], "package main") {
			programs++
			if got := runGo(t, pair[0]); got != pair[1] {
				t.Errorf("go/README.md: program output %q, want %q", got, pair[1])
			}
			continue
		}
		snippets = append(snippets, pair[0])
		wants = append(wants, pair[1])
	}
	if programs != 2 {
		t.Fatalf("go/README.md: got %d programs, want 2", programs)
	}
	if len(snippets) != 40 {
		t.Fatalf("go/README.md: got %d function examples, want 40", len(snippets))
	}
	var source, want strings.Builder
	source.WriteString("package main\n\nimport (\n\t\"fmt\"\n\n\tstability \"ricemath.com/stability\"\n)\n\n")
	for i, snippet := range snippets {
		source.WriteString("func example" + strconv.Itoa(i) + "() {\n")
		for _, line := range strings.Split(strings.TrimSuffix(snippet, "\n"), "\n") {
			source.WriteString("\t" + line + "\n")
		}
		source.WriteString("}\n\n")
		want.WriteString(wants[i] + "---\n")
	}
	source.WriteString("func main() {\n")
	for i := range snippets {
		source.WriteString("\texample" + strconv.Itoa(i) + "()\n\tfmt.Println(\"---\")\n")
	}
	source.WriteString("}\n")
	got := strings.Split(runGo(t, source.String()), "---\n")
	for i, line := range strings.Split(want.String(), "---\n") {
		if i < len(got) && got[i] != line {
			t.Errorf("go/README.md: example %d output %q, want %q", i+1, got[i], line)
		}
	}
}

// Given the quick start, when it is compared with the marked example, then code and output are equal.
func TestModuleReadmeHoldsTheExample(t *testing.T) {
	wantCode, wantOutput := firstMarkedExample(t)
	pairs := examplePairs(readModuleFile(t, "README.md"), "go")
	if len(pairs) == 0 {
		t.Fatal("go/README.md: no example")
	}
	var program, output string
	for _, pair := range pairs {
		if strings.HasPrefix(pair[0], "package main") {
			program, output = pair[0], pair[1]
			break
		}
	}
	_, body, ok := strings.Cut(program, "func main() {\n")
	if !ok {
		t.Fatal("go/README.md: no func main")
	}
	var code strings.Builder
	for _, line := range strings.SplitAfter(strings.TrimSuffix(body, "}\n"), "\n") {
		code.WriteString(strings.TrimPrefix(line, "\t"))
	}
	if code.String() != wantCode {
		t.Errorf("go/README.md: go block differs:\n%s\nwant:\n%s", code.String(), wantCode)
	}
	if output != wantOutput {
		t.Errorf("go/README.md: output %q, want %q", output, wantOutput)
	}
}

// Given go/README.md, when the functions are listed, then each of the 40 has its own section and a link.
func TestModuleReadmeNamesEveryFunction(t *testing.T) {
	readme := readModuleFile(t, "README.md")
	heading := regexp.MustCompile("(?m)^### `([A-Za-z]+)`")
	found := map[string]bool{}
	for _, match := range heading.FindAllStringSubmatch(readme, -1) {
		found[match[1]] = true
	}
	if len(found) != 40 {
		t.Errorf("go/README.md: got %d function sections, want 40", len(found))
	}
	for name := range found {
		if !strings.Contains(readme, "[`"+name+"`](#") {
			t.Errorf("go/README.md: no index link for %s", name)
		}
	}
}
