//! Tests for `ncli sync` on the small fixture project in `tests/fixtures/sync`.

#![cfg(unix)]

mod common;

use std::{collections::BTreeMap, path::PathBuf};

use common::{assert_golden, manifest_dir, Kind, Project};
use sha2::{Digest, Sha256};

const JOB_REGISTRY: &str = "src/config/job.registry.ts";

fn fixture() -> Project {
    let project = Project::new(Kind::Legacy);
    project.copy_tree(&manifest_dir().join("tests/fixtures/sync"));
    project
}

/// `sync jobs` writes registry imports in directory-walk order, which depends
/// on the filesystem (APFS and ext4 differ). Sort just those import lines so
/// the golden file is stable across machines; the hash map below them is a
/// BTreeMap and already deterministic.
fn normalized(mut files: BTreeMap<PathBuf, Vec<u8>>) -> BTreeMap<PathBuf, Vec<u8>> {
    if let Some(bytes) = files.get_mut(&PathBuf::from(JOB_REGISTRY)) {
        let text = String::from_utf8(bytes.clone()).unwrap();
        let (imports, rest): (Vec<&str>, Vec<&str>) =
            text.split_inclusive('\n').partition(|l| l.starts_with("import "));
        let mut imports = imports;
        imports.sort();
        // Header comment + blank line come first, then imports, then the rest.
        let (header, body) = rest.split_at(2);
        *bytes = [header, &imports[..], body].concat().concat().into_bytes();
    }
    files
}

/// The job hash scheme other services depend on: sha256("<module>:<Class>")[..32].
fn job_hash(module: &str, class: &str) -> String {
    let digest = Sha256::digest(format!("{module}:{class}").as_bytes());
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    hex[..32].to_string()
}

#[test]
fn sync_all_matches_golden() {
    let project = fixture();
    let out = project.run_ok(&["sync"], "");
    assert_golden("sync/all", &normalized(project.src_files()));

    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("broken.job.ts") && stderr.contains("EXCLUDED"),
        "expected a loud warning for the job without super():\n{stderr}"
    );
    assert!(
        !stderr.contains("common.job.ts"),
        "the abstract base job outside jobs/ must be skipped quietly:\n{stderr}"
    );
}

#[test]
fn sync_job_hashes_follow_documented_scheme() {
    let project = fixture();
    project.run_ok(&["sync", "jobs"], "");

    let registry = std::fs::read_to_string(project.path().join(JOB_REGISTRY)).unwrap();
    for (module, class, file) in [
        ("inventory", "ItemJob", "src/inventory/jobs/item.job.ts"),
        ("inventory", "ItemCategoryJob", "src/inventory/jobs/item.category.job.ts"),
        ("common", "AuditJob", "src/common/jobs/audit.job.ts"),
    ] {
        let hash = job_hash(module, class);
        assert!(
            registry.contains(&format!("\"{hash}\": {class},")),
            "{class} missing from registry:\n{registry}"
        );
        let source = std::fs::read_to_string(project.path().join(file)).unwrap();
        assert!(
            source.contains(&format!("super(\"{hash}\")")),
            "{file} not stamped with its hash:\n{source}"
        );
    }
    assert!(!registry.contains("BrokenJob"));
}

#[test]
fn sync_is_idempotent() {
    let project = fixture();
    project.run_ok(&["sync"], "");
    let first = project.src_files();
    project.run_ok(&["sync"], "");
    assert_eq!(first, project.src_files());
}
