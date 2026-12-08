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

const USER_ONLY: &str = r#"{
  "scopes": [
    { "name": "user", "column": "owner_id",
      "accessService": { "class": "OwnerAccessService", "path": "core" } }
  ]
}"#;

#[test]
fn single_scope_skips_the_prompt() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", USER_ONLY);
    // No scope answer in stdin: with one scope there is nothing to ask.
    let out = project.run_ok(&["generate", "service"], "Item\nItem\ninventory\n");
    assert!(!String::from_utf8_lossy(&out.stdout).contains("Select entity type"));

    let dir = project.path().join("src/inventory/services");
    let files: Vec<_> = fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(files, ["user.item.service.ts"]);
    // Optional fields default: variable = camelCased name, method = validateAccess.
    let source = fs::read_to_string(dir.join("user.item.service.ts")).unwrap();
    assert!(source.contains("if (record?.owner_id !== userId)"), "{source}");
}

#[test]
fn prompt_lists_configured_scopes() {
    let project = Project::new(Kind::Package);
    project.write(
        ".ncli.json",
        &fs::read_to_string(common::manifest_dir().join("tests/fixtures/config/tenant.ncli.json"))
            .unwrap(),
    );
    let out = project.run_ok(&["generate", "service"], "Item\nItem\ninventory\n1\n");
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(
        stdout.contains("1) Tenant specific\n2) User specific\n3) Both (default)\nEnter choice (1/2/3):"),
        "{stdout}"
    );
    assert!(project.path().join("src/inventory/services/tenant.item.service.ts").exists());
    assert!(!project.path().join("src/inventory/services/user.item.service.ts").exists());
}

#[test]
fn variable_and_route_can_be_overridden() {
    let project = Project::new(Kind::Package);
    project.write(
        ".ncli.json",
        r#"{ "scopes": [ { "name": "user", "column": "owner_id", "variable": "owner",
             "route": "me/", "accessService": { "class": "OwnerAccessService", "path": "core",
             "method": "hasRoles" } } ] }"#,
    );
    project.run_ok(&["generate", "controller"], "Item\nItem\ninventory\n");
    let source = fs::read_to_string(
        project.path().join("src/inventory/controllers/user.item.controller.ts"),
    )
    .unwrap();
    assert!(source.contains("@Controller('me/items')"), "{source}");
    assert!(source.contains("const owner = await this.ownerAccessService.hasRoles();"), "{source}");
    assert!(source.contains("OwnershipScope.for('owner_id', owner.id)"), "{source}");
}

fn assert_config_error(config: &str, expected: &[&str]) {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", config);
    assert_fails(&project, expected);
}

#[test]
fn scope_missing_column_is_rejected() {
    assert_config_error(
        r#"{ "scopes": [ { "name": "tenant",
             "accessService": { "class": "TenantAccessService", "path": "tenancy/x" } } ] }"#,
        &["Invalid .ncli.json", "scope `tenant` is missing `column`"],
    );
}

#[test]
fn scope_missing_access_service_is_rejected() {
    assert_config_error(
        r#"{ "scopes": [ { "name": "tenant", "column": "tenant_id" } ] }"#,
        &["scope `tenant` is missing `accessService`"],
    );
}

#[test]
fn empty_scope_list_is_rejected() {
    assert_config_error(r#"{ "scopes": [] }"#, &["`scopes` must list at least one scope"]);
}

#[test]
fn duplicate_scopes_are_rejected() {
    let scope = r#"{ "name": "user", "column": "owner_id",
                     "accessService": { "class": "OwnerAccessService", "path": "core" } }"#;
    assert_config_error(
        &format!(r#"{{ "scopes": [ {scope}, {scope} ] }}"#),
        &["scope `user` is listed more than once"],
    );
}

#[test]
fn bad_identifiers_are_rejected() {
    assert_config_error(
        r#"{ "scopes": [ { "name": "my-tenant", "column": "tenant_id",
             "accessService": { "class": "T", "path": "core" } } ] }"#,
        &["scope `name` must be a valid identifier", "my-tenant"],
    );
    assert_config_error(
        r#"{ "scopes": [ { "name": "all", "column": "x",
             "accessService": { "class": "T", "path": "core" } } ] }"#,
        &["scope name `all` is reserved"],
    );
}

#[test]
fn paths_must_stay_inside_src() {
    assert_config_error(
        r#"{ "module": { "imports": [ { "name": "TenancyModule", "path": "../tenancy" } ] } }"#,
        &["module import `TenancyModule`: `path` must be a path inside src/"],
    );
    assert_config_error(
        r#"{ "module": { "imports": [ { "name": "TenancyModule", "path": "src/tenancy/tenancy.module" } ] } }"#,
        &["drop the leading \"src/\""],
    );
}

#[test]
fn unknown_core_symbol_in_legacy_project_is_rejected() {
    // Legacy projects have no package to import arbitrary names from.
    let project = Project::new(Kind::Legacy);
    project.write(
        ".ncli.json",
        r#"{ "scopes": [ { "name": "tenant", "column": "tenant_id",
             "accessService": { "class": "TenantAccessService", "path": "core" } } ] }"#,
    );
    assert_fails(&project, &["`TenantAccessService` is set to come from \"core\""]);
}

#[test]
fn module_imports_apply_in_legacy_mode_too() {
    let project = Project::new(Kind::Legacy);
    project.write(
        ".ncli.json",
        r#"{ "module": { "imports": [ { "name": "TenancyModule", "path": "tenancy/tenancy.module" } ] } }"#,
    );
    project.run_ok(&["generate", "module"], "inventory\n");
    let source =
        fs::read_to_string(project.path().join("src/inventory/inventory.module.ts")).unwrap();
    assert!(source.contains("import { TenancyModule } from '../tenancy/tenancy.module';"), "{source}");
    assert!(
        source.contains("        UserModule,\n        TenancyModule,\n    ],"),
        "configured modules follow the legacy ones:\n{source}"
    );
}
