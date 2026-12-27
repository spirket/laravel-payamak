package payamak

import (
	"bytes"
	"context"
	_ "embed"
	"errors"
	"fmt"
	"go/ast"
	"go/format"
	"go/parser"
	"go/token"
	"io/fs"
	"os"
	"path"
	"path/filepath"
	"slices"

	"github.com/spirket/laravel-payamak/internal/migrations"
	"go.laravel.com"
	"go.laravel.com/console"
	"go.laravel.com/str"
)

//go:embed inbox.html
var inboxPage []byte

// publishCommand is payamak:publish. It copies files into the application, which
// then owns them. The package itself runs no migration and shows no page.
type publishCommand struct{ base string }

func (*publishCommand) Name() string { return "payamak:publish" }

func (*publishCommand) Description() string {
	return "Copy the migrations of payamak_messages or the inbox's page into your application"
}

func (*publishCommand) Arguments() []laravel.Argument {
	return []laravel.Argument{{Name: "WHAT", Description: "migrations or views", Required: true}}
}

func (p *publishCommand) Run(_ context.Context, c *console.Console) error {
	switch c.Args[0] {
	case "migrations":
		return p.migrations(c)
	case "views":
		return p.copy(c, "resources/views/payamak/inbox.html", inboxPage)
	default:
		return fmt.Errorf("payamak:publish copies `migrations` or `views`, not `%s`", c.Args[0])
	}
}

// migrations copies the migrations and adds them to the All list, as
// make:migration does.
func (p *publishCommand) migrations(c *console.Console) error {
	const list = "database/migrations/migrations.go"
	source, err := os.ReadFile(filepath.Join(p.base, list))
	if errors.Is(err, fs.ErrNotExist) {
		source, err = []byte(newMigrationsFile), nil
	}
	if err != nil {
		return err
	}
	source, name, err := listMigrations(source)
	if err != nil {
		return fmt.Errorf("`%s` can't get the migrations: %w", list, err)
	}

	for _, migration := range migrations.All {
		file := migration.Name + ".go"
		code, err := migrations.Files.ReadFile(file)
		if err != nil {
			return err
		}
		code = bytes.Replace(code, []byte("package migrations\n"), []byte("package "+name+"\n"), 1)
		if err := p.copy(c, path.Join("database/migrations", file), code); err != nil {
			return err
		}
	}

	return os.WriteFile(filepath.Join(p.base, list), source, 0o644)
}

const newMigrationsFile = `// Package migrations holds the application's database migrations.
// make:migration writes each one and adds it to All.
package migrations

import "go.laravel.com/db"

// All are the application's migrations, which migrate runs in name order.
var All = []db.Migration{
}
`

// listMigrations adds the migrations that the All list of source doesn't have. It
// also returns the package's name.
func listMigrations(source []byte) ([]byte, string, error) {
	files := token.NewFileSet()
	file, err := parser.ParseFile(files, "migrations.go", source, parser.ParseComments)
	if err != nil {
		return nil, "", err
	}
	list := allList(file)
	if list == nil {
		return nil, "", errors.New("it has no `All` list to add to")
	}

	var added []byte
	for _, migration := range migrations.All {
		if entry := fmt.Sprintf("%q", migration.Name); !bytes.Contains(source, []byte(entry)) {
			added = fmt.Appendf(added, "{Name: %s, Run: %s},\n", entry, str.Camel(migration.Name[len("2026_12_26_000000_"):]))
		}
	}
	if added == nil {
		return source, file.Name.Name, nil
	}
	end := files.Position(list.Rbrace).Offset
	head := source[:end]
	if len(list.Elts) > 0 {
		// A list on one line has no comma after its last entry.
		last := files.Position(list.Elts[len(list.Elts)-1].End()).Offset
		if !bytes.Contains(source[last:end], []byte(",")) {
			head = slices.Concat(source[:last], []byte(","), source[last:end])
		}
	}
	if head[len(head)-1] != '\n' {
		added = append([]byte("\n"), added...)
	}
	source, err = format.Source(slices.Concat(head, added, source[end:]))

	return source, file.Name.Name, err
}

// allList returns the list that var All is set to.
func allList(file *ast.File) *ast.CompositeLit {
	for _, decl := range file.Decls {
		variables, ok := decl.(*ast.GenDecl)
		if !ok || variables.Tok != token.VAR {
			continue
		}
		for _, spec := range variables.Specs {
			spec := spec.(*ast.ValueSpec)
			if i := slices.IndexFunc(spec.Names, func(name *ast.Ident) bool { return name.Name == "All" }); i >= 0 && i < len(spec.Values) {
				list, _ := spec.Values[i].(*ast.CompositeLit)

				return list
			}
		}
	}

	return nil
}

// copy writes a file into the application. It leaves one that is already there.
func (p *publishCommand) copy(c *console.Console, name string, data []byte) error {
	target := filepath.Join(p.base, filepath.FromSlash(name))
	if err := os.MkdirAll(filepath.Dir(target), 0o755); err != nil {
		return err
	}
	file, err := os.OpenFile(target, os.O_WRONLY|os.O_CREATE|os.O_EXCL, 0o644)
	if errors.Is(err, fs.ErrExist) {
		c.Warn("`" + name + "` already exists, so it was left as it is.")

		return nil
	}
	if err != nil {
		return err
	}
	_, err = file.Write(data)
	if err := errors.Join(err, file.Close()); err != nil {
		return err
	}
	c.Success("Copied to `" + name + "`.")

	return nil
}
