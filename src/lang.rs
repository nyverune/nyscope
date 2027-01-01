//! Lightweight, zero-parser programming language registry and comment-syntax definitions.

use std::path::Path;

/// Comment delimiter configuration for line/code/comment classification.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct CommentSyntax {
    /// Single-line comment prefix (e.g. `"//"`, `"#"`, `"--"`).
    pub line: Option<&'static str>,
    /// Multi-line block comment start/end markers (e.g. `("/*", "*/")`).
    pub block: Option<(&'static str, &'static str)>,
}

impl CommentSyntax {
    const C_LIKE: Self = Self {
        line: Some("//"),
        block: Some(("/*", "*/")),
    };
    const HASH: Self = Self {
        line: Some("#"),
        block: None,
    };
    const SQL_DASH: Self = Self {
        line: Some("--"),
        block: Some(("/*", "*/")),
    };
    const HTML: Self = Self {
        line: None,
        block: Some(("<!--", "-->")),
    };
    const CSS: Self = Self {
        line: None,
        block: Some(("/*", "*/")),
    };
    const LISP: Self = Self {
        line: Some(";"),
        block: None,
    };
    const NONE: Self = Self {
        line: None,
        block: None,
    };
}

/// Static language specification derived from file extension or special filename.
#[derive(Copy, Clone, Debug, Eq, PartialEq)]
pub struct LanguageSpec {
    /// Display name (e.g. `"Rust"`, `"TypeScript"`).
    pub name: &'static str,
    /// Canonical lowercase identifier for filters (e.g. `"rust"`, `"typescript"`).
    pub id: &'static str,
    /// Comment syntax used for code vs comment line counting.
    pub comments: CommentSyntax,
}

const UNKNOWN: LanguageSpec = LanguageSpec {
    name: "Other",
    id: "other",
    comments: CommentSyntax::NONE,
};

/// Detects the programming or markup [`LanguageSpec`] for `path` using filename and extension.
#[must_use]
pub fn detect_language(path: &Path) -> LanguageSpec {
    if let Some(file_name) = path.file_name().and_then(|n| n.to_str()) {
        let lower_name = file_name.to_ascii_lowercase();
        match lower_name.as_str() {
            "dockerfile" | "containerfile" => {
                return LanguageSpec {
                    name: "Dockerfile",
                    id: "dockerfile",
                    comments: CommentSyntax::HASH,
                };
            }
            name if name.starts_with("dockerfile.") || name.ends_with(".dockerfile") => {
                return LanguageSpec {
                    name: "Dockerfile",
                    id: "dockerfile",
                    comments: CommentSyntax::HASH,
                };
            }
            "makefile" | "gnumakefile" => {
                return LanguageSpec {
                    name: "Makefile",
                    id: "makefile",
                    comments: CommentSyntax::HASH,
                };
            }
            "justfile" => {
                return LanguageSpec {
                    name: "Just",
                    id: "just",
                    comments: CommentSyntax::HASH,
                };
            }
            "cmakelists.txt" => {
                return LanguageSpec {
                    name: "CMake",
                    id: "cmake",
                    comments: CommentSyntax::HASH,
                };
            }
            _ => {}
        }
    }

    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return UNKNOWN;
    };

    match ext.to_ascii_lowercase().as_str() {
        "rs" => LanguageSpec {
            name: "Rust",
            id: "rust",
            comments: CommentSyntax::C_LIKE,
        },
        "ts" | "mts" | "cts" => LanguageSpec {
            name: "TypeScript",
            id: "typescript",
            comments: CommentSyntax::C_LIKE,
        },
        "tsx" => LanguageSpec {
            name: "TSX",
            id: "tsx",
            comments: CommentSyntax::C_LIKE,
        },
        "js" | "mjs" | "cjs" => LanguageSpec {
            name: "JavaScript",
            id: "javascript",
            comments: CommentSyntax::C_LIKE,
        },
        "jsx" => LanguageSpec {
            name: "JSX",
            id: "jsx",
            comments: CommentSyntax::C_LIKE,
        },
        "py" | "pyi" => LanguageSpec {
            name: "Python",
            id: "python",
            comments: CommentSyntax::HASH,
        },
        "go" => LanguageSpec {
            name: "Go",
            id: "go",
            comments: CommentSyntax::C_LIKE,
        },
        "c" | "h" => LanguageSpec {
            name: "C",
            id: "c",
            comments: CommentSyntax::C_LIKE,
        },
        "cc" | "cpp" | "cxx" | "hpp" | "hh" | "hxx" => LanguageSpec {
            name: "C++",
            id: "cpp",
            comments: CommentSyntax::C_LIKE,
        },
        "cs" => LanguageSpec {
            name: "C#",
            id: "csharp",
            comments: CommentSyntax::C_LIKE,
        },
        "java" => LanguageSpec {
            name: "Java",
            id: "java",
            comments: CommentSyntax::C_LIKE,
        },
        "kt" | "kts" => LanguageSpec {
            name: "Kotlin",
            id: "kotlin",
            comments: CommentSyntax::C_LIKE,
        },
        "swift" => LanguageSpec {
            name: "Swift",
            id: "swift",
            comments: CommentSyntax::C_LIKE,
        },
        "zig" => LanguageSpec {
            name: "Zig",
            id: "zig",
            comments: CommentSyntax {
                line: Some("//"),
                block: None,
            },
        },
        "rb" => LanguageSpec {
            name: "Ruby",
            id: "ruby",
            comments: CommentSyntax::HASH,
        },
        "php" => LanguageSpec {
            name: "PHP",
            id: "php",
            comments: CommentSyntax::C_LIKE,
        },
        "lua" => LanguageSpec {
            name: "Lua",
            id: "lua",
            comments: CommentSyntax {
                line: Some("--"),
                block: Some(("--[[", "]]")),
            },
        },
        "sh" | "bash" | "zsh" | "fish" => LanguageSpec {
            name: "Shell",
            id: "shell",
            comments: CommentSyntax::HASH,
        },
        "ps1" | "psm1" => LanguageSpec {
            name: "PowerShell",
            id: "powershell",
            comments: CommentSyntax {
                line: Some("#"),
                block: Some(("<#", "#>")),
            },
        },
        "qml" => LanguageSpec {
            name: "QML",
            id: "qml",
            comments: CommentSyntax::C_LIKE,
        },
        "vue" => LanguageSpec {
            name: "Vue",
            id: "vue",
            comments: CommentSyntax::HTML,
        },
        "svelte" => LanguageSpec {
            name: "Svelte",
            id: "svelte",
            comments: CommentSyntax::HTML,
        },
        "astro" => LanguageSpec {
            name: "Astro",
            id: "astro",
            comments: CommentSyntax::HTML,
        },
        "html" | "htm" | "xml" | "svg" => LanguageSpec {
            name: "HTML/XML",
            id: "html",
            comments: CommentSyntax::HTML,
        },
        "css" => LanguageSpec {
            name: "CSS",
            id: "css",
            comments: CommentSyntax::CSS,
        },
        "scss" | "sass" | "less" => LanguageSpec {
            name: "SCSS",
            id: "scss",
            comments: CommentSyntax::C_LIKE,
        },
        "sql" => LanguageSpec {
            name: "SQL",
            id: "sql",
            comments: CommentSyntax::SQL_DASH,
        },
        "json" | "jsonc" => LanguageSpec {
            name: "JSON",
            id: "json",
            comments: CommentSyntax::C_LIKE,
        },
        "toml" => LanguageSpec {
            name: "TOML",
            id: "toml",
            comments: CommentSyntax::HASH,
        },
        "yaml" | "yml" => LanguageSpec {
            name: "YAML",
            id: "yaml",
            comments: CommentSyntax::HASH,
        },
        "md" | "markdown" | "mdx" => LanguageSpec {
            name: "Markdown",
            id: "markdown",
            comments: CommentSyntax::HTML,
        },
        "nix" => LanguageSpec {
            name: "Nix",
            id: "nix",
            comments: CommentSyntax {
                line: Some("#"),
                block: Some(("/*", "*/")),
            },
        },
        "ex" | "exs" => LanguageSpec {
            name: "Elixir",
            id: "elixir",
            comments: CommentSyntax::HASH,
        },
        "hs" => LanguageSpec {
            name: "Haskell",
            id: "haskell",
            comments: CommentSyntax {
                line: Some("--"),
                block: Some(("{-", "-}")),
            },
        },
        "clj" | "cljs" | "el" | "lisp" | "scm" => LanguageSpec {
            name: "Lisp",
            id: "lisp",
            comments: CommentSyntax::LISP,
        },
        "dart" => LanguageSpec {
            name: "Dart",
            id: "dart",
            comments: CommentSyntax::C_LIKE,
        },
        "scala" => LanguageSpec {
            name: "Scala",
            id: "scala",
            comments: CommentSyntax::C_LIKE,
        },
        "r" => LanguageSpec {
            name: "R",
            id: "r",
            comments: CommentSyntax::HASH,
        },
        "proto" => LanguageSpec {
            name: "Protobuf",
            id: "protobuf",
            comments: CommentSyntax::C_LIKE,
        },
        "graphql" | "gql" => LanguageSpec {
            name: "GraphQL",
            id: "graphql",
            comments: CommentSyntax::HASH,
        },
        "tf" | "tfvars" => LanguageSpec {
            name: "Terraform",
            id: "terraform",
            comments: CommentSyntax::HASH,
        },
        "hcl" => LanguageSpec {
            name: "HCL",
            id: "hcl",
            comments: CommentSyntax::HASH,
        },
        "ini" | "conf" | "cfg" => LanguageSpec {
            name: "Config",
            id: "config",
            comments: CommentSyntax::HASH,
        },
        "txt" => LanguageSpec {
            name: "Text",
            id: "text",
            comments: CommentSyntax::NONE,
        },
        _ => UNKNOWN,
    }
}

/// Checks whether `spec` matches a user-supplied language filter token (case-insensitive,
/// supporting common aliases like `"rs"` -> Rust, `"ts"` -> TypeScript, `"py"` -> Python).
#[must_use]
pub fn language_matches_filter(spec: LanguageSpec, filter: &str) -> bool {
    let f = filter.trim().to_ascii_lowercase();
    if f.is_empty() {
        return true;
    }
    if spec.id == f || spec.name.eq_ignore_ascii_case(&f) {
        return true;
    }
    match f.as_str() {
        "rs" => spec.id == "rust",
        "ts" => matches!(spec.id, "typescript" | "tsx"),
        "js" => matches!(spec.id, "javascript" | "jsx"),
        "py" => spec.id == "python",
        "c++" | "cxx" => spec.id == "cpp",
        "c#" | "cs" => spec.id == "csharp",
        "sh" | "bash" | "zsh" | "fish" => spec.id == "shell",
        "yml" => spec.id == "yaml",
        "md" | "mdx" => spec.id == "markdown",
        "tf" | "tfvars" | "terraform" => matches!(spec.id, "terraform" | "hcl"),
        "hcl" => matches!(spec.id, "hcl" | "terraform"),
        "docker" | "containerfile" => spec.id == "dockerfile",
        "component" => matches!(spec.id, "vue" | "svelte" | "astro"),
        _ => false,
    }
}
