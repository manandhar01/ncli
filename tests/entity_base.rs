//! `.ncli.json` -> `entityBase`: the class generated entities extend.
//!
//! Goldens hold only the generated entity, under `tests/golden/entity_base/`.

#![cfg(unix)]

mod common;

use std::fs;

use common::{assert_golden, Kind, Project, Tree};

const ENTITY_FILE: &str = "src/inventory/entities/item.category.entity.ts";

fn entity_tree(project: &Project) -> Tree {
    project.run_ok(&["generate", "entity"], "item_categories\nItemCategory\ninventory\n");
    project
        .src_files()
        .into_iter()
        .filter(|(path, _)| path.ends_with("item.category.entity.ts"))
        .collect()
}

fn with_base(kind: Kind, class: &str, path: &str) -> Project {
    let project = Project::new(kind);
    project.write(
        ".ncli.json",
        &format!(r#"{{ "entityBase": {{ "class": "{class}", "path": "{path}" }} }}"#),
    );
    project
}

#[test]
fn project_path_base_class() {
    let project = with_base(Kind::Package, "BusinessScopedEntity", "business/libraries/business.scoped");
    assert_golden("entity_base/package_project_path", &entity_tree(&project));
}

#[test]
fn core_base_class_merges_into_the_core_import() {
    let project = with_base(Kind::Package, "BusinessScopedEntity", "core");
    assert_golden("entity_base/package_core", &entity_tree(&project));
}

#[test]
fn project_path_base_class_in_legacy_project() {
    let project = with_base(Kind::Legacy, "BusinessScopedEntity", "./business/libraries/business.scoped.ts");
    assert_golden("entity_base/legacy_project_path", &entity_tree(&project));
}

#[test]
fn default_is_common_entity_from_core() {
    for (kind, import) in [
        (Kind::Legacy, "import { CommonEntity } from '../../common/libraries/common.entity';"),
        (Kind::Package, "import { CommonEntity } from '@lumivyatechnology/nest-core';"),
    ] {
        let project = Project::new(kind);
        // A config without `entityBase` keeps the default too.
        project.write(".ncli.json", "{}");
        entity_tree(&project);
        let source = fs::read_to_string(project.path().join(ENTITY_FILE)).unwrap();
        assert!(source.contains(import), "{source}");
        assert!(source.contains("export class ItemCategoryEntity extends CommonEntity {}"), "{source}");
    }
}

fn assert_config_error(kind: Kind, config: &str, expected: &[&str]) {
    let project = Project::new(kind);
    project.write(".ncli.json", config);
    let out = project.run(&["generate", "entity"], "items\nItem\ninventory\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "expected failure for {config}\n{stderr}");
    for needle in std::iter::once(&"Invalid .ncli.json").chain(expected) {
        assert!(stderr.contains(needle), "stderr lacks {needle:?}:\n{stderr}");
    }
    assert!(!project.path().join("src/inventory").exists(), "nothing should be generated");
}

#[test]
fn class_and_path_are_required() {
    assert_config_error(
        Kind::Package,
        r#"{ "entityBase": { "path": "core" } }"#,
        &["`entityBase` is missing `class`"],
    );
    assert_config_error(
        Kind::Package,
        r#"{ "entityBase": { "class": "BusinessScopedEntity" } }"#,
        &["`entityBase` is missing `path`"],
    );
}

#[test]
fn unknown_keys_are_rejected() {
    assert_config_error(
        Kind::Package,
        r#"{ "entityBase": { "class": "X", "path": "core", "file": "x" } }"#,
        &["unknown field `file`"],
    );
}

#[test]
fn bad_class_and_path_are_rejected() {
    assert_config_error(
        Kind::Package,
        r#"{ "entityBase": { "class": "Business-Scoped", "path": "core" } }"#,
        &["`entityBase.class` must be a valid identifier"],
    );
    assert_config_error(
        Kind::Package,
        r#"{ "entityBase": { "class": "X", "path": "../outside/x" } }"#,
        &["`entityBase.path` must be a path inside src/"],
    );
    assert_config_error(
        Kind::Package,
        r#"{ "entityBase": { "class": "X", "path": "" } }"#,
        &["`entityBase.path` must not be empty"],
    );
}

#[test]
fn entity_file_as_base_is_rejected() {
    assert_config_error(
        Kind::Package,
        r#"{ "entityBase": { "class": "BusinessScopedEntity", "path": "business/libraries/business.scoped.entity" } }"#,
        &["must not point at a `.entity.ts` file"],
    );
}

#[test]
fn unknown_core_class_in_legacy_project_is_rejected() {
    assert_config_error(
        Kind::Legacy,
        r#"{ "entityBase": { "class": "BusinessScopedEntity", "path": "core" } }"#,
        &["`BusinessScopedEntity` is set to come from \"core\""],
    );
}
