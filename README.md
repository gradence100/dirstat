# dirstat — directory tree with .gitignore awareness

A fast recursive directory tree viewer that respects `.gitignore` rules and supports multiple output formats. Can sort by file size to show what's taking up space.

## Why dirstat?

The standard `tree` command is great, but it doesn't read `.gitignore` — so it shows build artifacts, node_modules, and other ignored clutter. `dirstat` filters those out automatically, giving you a clean picture of what actually matters in a project.

## Features

- **.gitignore-aware** — uses the `ignore` crate, same engine as `ripgrep`
- **Four output formats**:
  - `tree` — classic ASCII tree (default)
  - `json` — machine-readable JSON
  - `mermaid` — Mermaid.js flowchart (paste into Markdown or Mermaid renderers)
  - `paths` — flat TSV list of path/type/size, ideal for diffing with sidecomp
- **File sizes** shown in tree mode
- **Single binary** — no runtime dependencies

## Usage

```
$ dirstat [OPTIONS] [DIRECTORY]

Options:
  -f, --format <tree|json|mermaid|paths>   Output format (default: tree)
  -s, --sort                           Sort by size (largest first)
  -h, --help                         Print this help
```

### Examples

**Default tree view:**
```
$ dirstat
myproject/
├── Cargo.toml
├── README.md
├── src/
│   └── main.rs
└── tests/
    └── integration.rs
```

**JSON output (for programmatic use):**
```
$ dirstat -f json
{
  "name": "myproject",
  "type": "directory",
  "children": [
    {"name": "Cargo.toml", "type": "file", "size": 159},
    ...
  ]
}
```

**Mermaid flowchart (for docs):**
```
$ dirstat -f mermaid
```

**Paths output (for comparison tools):**
```
$ dirstat -f paths
myproject	directory	0
myproject/Cargo.toml	file	159
myproject/README.md	file	1866
myproject/src	directory	0
myproject/src/main.rs	file	1342
```

Combine with `sidecomp` for structured directory diff:

```
sidecomp "dirstat -f json dir_a" "dirstat -f json dir_b" --json-diff
```

## What about `tree`?

|                    | `tree` | `dirstat` |
|--------------------|--------|-----------|
| .gitignore respect | ❌     | ✅        |
| JSON output        | ❌     | ✅        |
| Mermaid output     | ❌     | ✅        |
| File sizes         | ✅     | ✅        |
| Single binary      | ✅     | ✅        |

## Build & Test

```bash
cargo build --release
cargo test
```

## License

MIT
