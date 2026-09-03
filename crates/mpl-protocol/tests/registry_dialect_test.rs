//! Registry schema dialect conformance.
//!
//! MPL's public documentation and registry declare JSON Schema 2020-12. These
//! tests walk the real `registry/` tree and assert that every schema actually
//! compiles through `SchemaValidator`, so a schema using a dialect the
//! validator cannot handle fails CI rather than silently downgrading at
//! runtime.

use mpl_core::validation::SchemaValidator;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

/// Repository `registry/` directory, resolved from this crate's manifest.
fn registry_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("registry")
}

fn json_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            json_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "json") {
            out.push(path);
        }
    }
}

/// Only files that are actually JSON Schema documents. The registry also holds
/// example payloads, assertion documents and ontology documents, none of which
/// the validator compiles.
///
/// The `type` keyword alone is not sufficient to identify a schema: an example
/// payload may legitimately carry a domain field called `type` whose value is
/// not a JSON Schema type name (`"type": "human-review"`, for instance).
fn is_schema_document(path: &Path, value: &Value) -> bool {
    // Example payloads live under an `examples/` directory by convention.
    if path
        .components()
        .any(|c| c.as_os_str().eq_ignore_ascii_case("examples"))
    {
        return false;
    }

    const SCHEMA_TYPES: [&str; 7] = [
        "object", "array", "string", "number", "integer", "boolean", "null",
    ];
    let type_is_schema_like = match value.get("type") {
        Some(Value::String(s)) => SCHEMA_TYPES.contains(&s.as_str()),
        Some(Value::Array(items)) => items
            .iter()
            .all(|i| i.as_str().is_some_and(|s| SCHEMA_TYPES.contains(&s))),
        Some(_) => false,
        None => false,
    };

    type_is_schema_like
        || value.get("properties").is_some()
        || value.get("$defs").is_some()
        || value.get("allOf").is_some()
        || value.get("oneOf").is_some()
        || value.get("anyOf").is_some()
}

#[test]
fn every_registry_schema_compiles() {
    let root = registry_root();
    assert!(root.is_dir(), "registry directory not found at {root:?}");

    let mut files = Vec::new();
    json_files(&root, &mut files);
    files.sort();
    assert!(!files.is_empty(), "no JSON files found under {root:?}");

    let mut compiled = 0usize;
    let mut failures = Vec::new();

    for path in &files {
        let raw = fs::read_to_string(path).expect("readable registry file");
        let value: Value = match serde_json::from_str(&raw) {
            Ok(v) => v,
            Err(e) => {
                failures.push(format!("{}: invalid JSON: {e}", path.display()));
                continue;
            }
        };
        if !is_schema_document(path, &value) {
            continue;
        }

        let mut validator = SchemaValidator::new();
        match validator.register("registry.Probe.v1", value) {
            Ok(()) => compiled += 1,
            Err(e) => failures.push(format!("{}: {e}", path.display())),
        }
    }

    assert!(
        failures.is_empty(),
        "{} registry schema(s) failed to compile:\n  {}",
        failures.len(),
        failures.join("\n  ")
    );
    assert!(
        compiled > 0,
        "no schema documents were compiled -- the detection heuristic is wrong"
    );
    println!("compiled {compiled} registry schema documents");
}

#[test]
fn registry_schemas_declare_a_supported_dialect_or_none() {
    // A `$schema` that names an unrecognised JSON Schema dialect would be
    // silently downgraded to Draft 7 by the underlying crate. MPL defaults such
    // documents to 2020-12 instead, but a genuinely unknown *dialect* URI in a
    // schema document is still a mistake worth catching here.
    let root = registry_root();
    let mut files = Vec::new();
    json_files(&root, &mut files);

    const KNOWN_DIALECTS: [&str; 5] = [
        "https://json-schema.org/draft/2020-12/schema",
        "https://json-schema.org/draft/2019-09/schema",
        "http://json-schema.org/draft-07/schema",
        "http://json-schema.org/draft-06/schema",
        "http://json-schema.org/draft-04/schema",
    ];

    let mut suspect = Vec::new();
    for path in &files {
        let Ok(raw) = fs::read_to_string(path) else {
            continue;
        };
        let Ok(value) = serde_json::from_str::<Value>(&raw) else {
            continue;
        };
        if !is_schema_document(path, &value) {
            continue;
        }
        if let Some(url) = value.get("$schema").and_then(Value::as_str) {
            let trimmed = url.trim_end_matches('#');
            // MPL document-type URIs are expected and handled; only flag values
            // that look like a JSON Schema dialect but are not one we support.
            if !KNOWN_DIALECTS.contains(&trimmed) && trimmed.contains("json-schema.org") {
                suspect.push(format!("{}: {url}", path.display()));
            }
        }
    }

    assert!(
        suspect.is_empty(),
        "schema(s) declare an unsupported JSON Schema dialect:\n  {}",
        suspect.join("\n  ")
    );
}
