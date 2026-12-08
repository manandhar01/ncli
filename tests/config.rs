//! How ncli picks the core import source, and how it reports bad config.

#![cfg(unix)]

mod common;

use std::fs;

use common::{Kind, Project};

fn entity(project: &Project) -> String {
    project.run_ok(&["generate", "entity"], "items\nItem\ninventory\n");
    fs::read_to_string(project.path().join("src/inventory/entities/item.entity.ts")).unwrap()
}

#[test]
fn legacy_project_imports_from_local_common() {
    let source = entity(&Project::new(Kind::Legacy));
    assert!(source.contains("from '../../common/libraries/common.entity';"), "{source}");
}

#[test]
fn nest_core_dependency_switches_to_package_imports() {
    let source = entity(&Project::new(Kind::Package));
    assert!(source.contains("import { CommonEntity } from '@lumivyatechnology/nest-core';"), "{source}");
}

#[test]
fn nest_core_dev_dependency_counts_too() {
    let project = Project::new(Kind::Legacy);
    project.write(
        "package.json",
        r#"{ "devDependencies": { "@lumivyatechnology/nest-core": "^0.1.1" } }"#,
    );
    assert!(entity(&project).contains("from '@lumivyatechnology/nest-core';"));
}

#[test]
fn config_imports_core_wins_over_package_json() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", r#"{ "imports": { "core": "@acme/core" } }"#);
    assert!(entity(&project).contains("import { CommonEntity } from '@acme/core';"));
}

#[test]
fn config_in_legacy_project_uses_generic_scope_calls() {
    // Any .ncli.json opts into OwnershipScope.for(); only an unconfigured
    // legacy project keeps forBusiness()/forOwner().
    let project = Project::new(Kind::Legacy);
    project.write(".ncli.json", r#"{ "imports": { "core": "@acme/core" } }"#);
    project.run_ok(&["generate", "controller"], "Item\nItem\ninventory\n2\n");
    let source = fs::read_to_string(
        project.path().join("src/inventory/controllers/user.item.controller.ts"),
    )
    .unwrap();
    assert!(source.contains("OwnershipScope.for('owner_id', owner.id)"), "{source}");
    assert!(!source.contains("forOwner"), "{source}");
}

fn assert_fails(project: &Project, expected: &[&str]) {
    let out = project.run(&["generate", "entity"], "items\nItem\ninventory\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "expected failure, got success\n{stderr}");
    for needle in expected {
        assert!(stderr.contains(needle), "stderr lacks {needle:?}:\n{stderr}");
    }
    assert!(
        !project.path().join("src/inventory").exists(),
        "nothing should be generated when config is invalid"
    );
}

#[test]
fn malformed_config_is_a_clear_error() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", "{ \"imports\": { \"core\": ");
    assert_fails(&project, &["Invalid .ncli.json", "EOF"]);
}

#[test]
fn unknown_config_keys_are_rejected() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", r#"{ "import": { "core": "x" } }"#);
    assert_fails(&project, &["Invalid .ncli.json", "unknown field `import`"]);
}

#[test]
fn empty_core_source_is_rejected() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", r#"{ "imports": { "core": " " } }"#);
    assert_fails(&project, &["`imports.core` must not be empty"]);
}

#[test]
fn malformed_package_json_is_a_clear_error() {
    let project = Project::new(Kind::Legacy);
    project.write("package.json", "{ nope");
    assert_fails(&project, &["Invalid package.json"]);
}
