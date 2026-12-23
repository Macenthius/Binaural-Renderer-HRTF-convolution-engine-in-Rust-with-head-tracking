//! Fails when a code file has no explanation or diagram, or when a document
//! is left behind after its code file was removed.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

const CODE_FOLDERS: [&str; 4] = ["src", "examples", "tests", "tools"];

/// Collects files below `folder` whose names end in one of `endings`, as paths
/// relative to `base` with forward slashes. A missing folder counts as empty.
fn collect(base: &Path, folder: &Path, endings: &[&str], found: &mut BTreeSet<String>) {
    if !folder.exists() {
        return;
    }
    for entry in fs::read_dir(folder).expect("folder should be readable") {
        let path = entry.expect("entry should be readable").path();
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        if path.is_dir() {
            // Skip installed Python packages and Python's cache.
            if name != ".venv" && name != "__pycache__" {
                collect(base, &path, endings, found);
            }
        } else if endings.iter().any(|ending| name.ends_with(ending)) {
            let relative = path.strip_prefix(base).unwrap();
            found.insert(relative.to_string_lossy().replace('\\', "/"));
        }
    }
}

#[test]
fn every_code_file_has_an_explanation_and_a_diagram() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut code = BTreeSet::new();
    for folder in CODE_FOLDERS {
        collect(root, &root.join(folder), &[".rs", ".py", ".ps1"], &mut code);
    }
    assert!(code.contains("src/lib.rs"), "the file search is broken");

    let mut problems = Vec::new();
    for kind in ["docs/files", "docs/diagrams"] {
        let base = root.join(kind);
        let mut documents = BTreeSet::new();
        collect(&base, &base, &[".md"], &mut documents);

        let expected: BTreeSet<String> = code.iter().map(|c| format!("{c}.md")).collect();
        for path in expected.difference(&documents) {
            problems.push(format!("missing: {kind}/{path}"));
        }
        for path in documents.difference(&expected) {
            problems.push(format!("no matching code file: {kind}/{path}"));
        }
        if kind == "docs/diagrams" {
            for path in &documents {
                let text = fs::read_to_string(base.join(path)).unwrap();
                if !text.contains("```mermaid") {
                    problems.push(format!("no Mermaid diagram in {kind}/{path}"));
                }
            }
        }
    }
    assert!(problems.is_empty(), "\n{}", problems.join("\n"));
}
