//! Architecture rules as an executable test.
//!
//! Dependencies must point inward: `api → services → domain`, services use `views` and `ports`,
//! and only the adapters (`repositories`, `llm`) touch sqlx / reqwest.
//! `cargo test --test architecture` fails if any layer imports something it must not.

use std::{
    fs,
    path::{Path, PathBuf},
};

/// (layer directory under `src/`, forbidden paths for files in that layer)
const RULES: &[(&str, &[&str])] = &[
    (
        "domain",
        &[
            "sqlx",
            "axum",
            "reqwest",
            "tokio",
            "tower_http",
            "crate::views",
            "crate::ports",
            "crate::services",
            "crate::repositories",
            "crate::llm",
            "crate::api",
            "crate::state",
            "crate::config",
        ],
    ),
    (
        "views",
        &[
            "sqlx",
            "axum",
            "reqwest",
            "tokio",
            "tower_http",
            "crate::ports",
            "crate::services",
            "crate::repositories",
            "crate::llm",
            "crate::api",
            "crate::state",
            "crate::config",
        ],
    ),
    (
        "ports",
        &[
            "crate::views",
            "sqlx",
            "axum",
            "reqwest",
            "tower_http",
            "crate::services",
            "crate::repositories",
            "crate::llm",
            "crate::api",
            "crate::state",
        ],
    ),
    (
        "services",
        &[
            "sqlx",
            "axum",
            "reqwest",
            "tower_http",
            "crate::repositories",
            "crate::llm",
            "crate::api",
            "crate::state",
        ],
    ),
    (
        "api",
        &[
            "sqlx",
            "reqwest",
            "crate::repositories",
            "crate::llm",
            "crate::ports",
        ],
    ),
    (
        "repositories",
        &[
            "crate::views",
            "axum",
            "reqwest",
            "crate::services",
            "crate::api",
            "crate::llm",
            "crate::state",
        ],
    ),
    (
        "clock",
        &[
            "sqlx",
            "axum",
            "reqwest",
            "crate::services",
            "crate::api",
            "crate::repositories",
            "crate::llm",
            "crate::state",
        ],
    ),
    (
        "llm",
        &[
            "crate::views",
            "sqlx",
            "axum",
            "crate::services",
            "crate::api",
            "crate::repositories",
            "crate::state",
        ],
    ),
    // The composition root may name every adapter, but HTTP clients are built inside `llm/`.
    ("state", &["reqwest"]),
];

#[test]
fn layers_only_depend_inward() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut violations = Vec::new();

    for (layer, forbidden) in RULES {
        // A layer is the folder `src/<layer>/` plus its module file `src/<layer>.rs`.
        let mut files = rust_files(&src.join(layer));
        let module_file = src.join(format!("{layer}.rs"));
        if module_file.is_file() {
            files.push(module_file);
        }

        for file in files {
            let code = fs::read_to_string(&file).unwrap_or_default();
            for (number, statement) in statements(&code) {
                for path in *forbidden {
                    if mentions(&statement, path) {
                        violations.push(format!(
                            "{}:{number}: `{layer}` must not use `{path}`",
                            file.strip_prefix(&src).unwrap_or(&file).display()
                        ));
                    }
                }
            }
        }
    }

    assert!(
        violations.is_empty(),
        "architecture violations (see AGENTS.md, 'Backend architecture'):\n{}",
        violations.join("\n")
    );
}

/// Every route's file has the same name in each layer (`backend/CLAUDE.md`, "Naming across
/// layers").
#[test]
fn every_handler_file_has_its_dto_service_and_test_file() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let missing: Vec<String> = rust_files(&root.join("src/api/handlers"))
        .iter()
        .filter_map(|handler| handler.file_name()?.to_str())
        .flat_map(|name| {
            ["src/api/dto", "src/services", "tests/api"].map(|layer| format!("{layer}/{name}"))
        })
        .filter(|file| !root.join(file).is_file())
        .collect();
    assert!(
        missing.is_empty(),
        "missing files (see backend/CLAUDE.md, 'Naming across layers'): {missing:?}"
    );
}

/// All `.rs` files under `dir`, recursively. A missing folder simply yields nothing.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(dir) else {
        return Vec::new();
    };
    entries
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .flat_map(|path| {
            if path.is_dir() {
                rust_files(&path)
            } else if path.extension().is_some_and(|ext| ext == "rs") {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}

/// Source split into checkable units with their 1-based start line, whitespace removed:
/// each `use` statement as one unit (even when it spans several lines), every other line alone.
/// Comments and the inline `#[cfg(test)]` module are skipped.
fn statements(code: &str) -> Vec<(usize, String)> {
    let mut units = Vec::new();
    let mut pending: Option<(usize, String)> = None;

    for (index, raw) in code.lines().enumerate() {
        let line = raw.trim();
        if line.starts_with("#[cfg(test)]") {
            break;
        }
        if line.starts_with("//") {
            continue;
        }
        let compact: String = line.chars().filter(|c| !c.is_whitespace()).collect();

        if let Some((start, mut text)) = pending.take() {
            text.push_str(&compact);
            if compact.contains(';') {
                units.push((start, text));
            } else {
                pending = Some((start, text));
            }
        } else if is_use(&compact) && !compact.contains(';') {
            pending = Some((index + 1, compact));
        } else {
            units.push((index + 1, compact));
        }
    }
    units.extend(pending);
    units
}

fn is_use(compact: &str) -> bool {
    compact.starts_with("use")
        || compact.starts_with("pubuse")
        || compact.starts_with("pub(crate)use")
}

/// True if the unit imports or calls through `path`, including grouped imports
/// like `use crate::{domain::x, repositories::y};`.
fn mentions(unit: &str, path: &str) -> bool {
    if let Some(module) = path.strip_prefix("crate::") {
        let direct = ["::", ";", ",", "}"]
            .iter()
            .any(|end| has_segment(unit, &format!("{path}{end}")));
        let grouped = unit.contains("crate::{")
            && ["{", ","].iter().any(|start| {
                ["::", ",", "}"]
                    .iter()
                    .any(|end| unit.contains(&format!("{start}{module}{end}")))
            });
        direct || grouped
    } else {
        let imported = ["use", "pubuse", "pub(crate)use"].iter().any(|keyword| {
            unit.starts_with(&format!("{keyword}{path}::")) || unit == format!("{keyword}{path};")
        });
        imported || has_segment(unit, &format!("{path}::"))
    }
}

/// `needle` occurs in `haystack` and is not the tail of a longer identifier or path.
fn has_segment(haystack: &str, needle: &str) -> bool {
    haystack.match_indices(needle).any(|(at, _)| {
        haystack[..at]
            .chars()
            .next_back()
            .is_none_or(|before| !(before.is_alphanumeric() || before == '_' || before == ':'))
    })
}
