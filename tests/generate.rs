//! Golden-file tests for `ncli generate`.
//!
//! Each setup module builds a fixture project and runs every generator against
//! it; output must match `tests/golden/<setup>/<case>/` byte for byte.

#![cfg(unix)]

mod common;

use common::{assert_golden, Kind, Project};

const ENTITY: &str = "ItemCategory";
const TABLE: &str = "item_categories";
const MODULE: &str = "inventory";

/// One generator invocation: golden name, CLI args, and answers to its prompts.
struct Case<'a> {
    name: &'a str,
    args: &'a [&'a str],
    stdin: String,
}

fn run_case(setup: &str, project: Project, case: Case<'_>) {
    project.run_ok(case.args, &case.stdin);
    assert_golden(&format!("{setup}/{}", case.name), &project.src_files());
}

/// `generate all` answers: table, entity, module, then the controller prompts.
fn all(rest: &str) -> String {
    format!("{TABLE}\n{ENTITY}\n{MODULE}\n{rest}")
}

/// Answers for generators that ask name, entity, module.
fn named_entity(rest: &str) -> String {
    format!("{ENTITY}\n{ENTITY}\n{MODULE}\n{rest}")
}

/// Every generator, exercised once per setup. Scope choices are given by
/// position, so the same answers work for any scope list: "1" is the first
/// scope, "2" the second, an empty answer is the "all" default.
macro_rules! cases {
    () => {
        #[test]
        fn all_default() {
            // controller: yes; scope: all; listing: yes; processor: yes
            run_case(SETUP, project(), Case { name: "all_default", args: &["generate"], stdin: all("\n\n\n\n") });
        }

        #[test]
        fn all_first_scope() {
            run_case(SETUP, project(), Case { name: "all_first_scope", args: &["generate", "all"], stdin: all("y\n1\ny\ny\n") });
        }

        #[test]
        fn all_second_scope_no_children() {
            run_case(SETUP, project(), Case { name: "all_second_scope_no_children", args: &["generate", "all"], stdin: all("y\n2\nn\nn\n") });
        }

        #[test]
        fn all_no_controller() {
            run_case(SETUP, project(), Case { name: "all_no_controller", args: &["generate", "all"], stdin: all("n\n") });
        }

        #[test]
        fn controller() {
            run_case(SETUP, project(), Case { name: "controller", args: &["generate", "controller"], stdin: named_entity("\n") });
        }

        #[test]
        fn service() {
            run_case(SETUP, project(), Case { name: "service", args: &["generate", "service"], stdin: named_entity("\n") });
        }

        #[test]
        fn dto_default() {
            run_case(SETUP, project(), Case { name: "dto_default", args: &["generate", "dto"], stdin: format!("{ENTITY}\n{MODULE}\n1\n") });
        }

        #[test]
        fn dto_find() {
            run_case(SETUP, project(), Case { name: "dto_find", args: &["generate", "dto"], stdin: format!("{ENTITY}\n{MODULE}\n2\n") });
        }

        #[test]
        fn dto_list_filter() {
            run_case(SETUP, project(), Case { name: "dto_list_filter", args: &["generate", "dto"], stdin: format!("{ENTITY}\n{MODULE}\n3\n") });
        }

        #[test]
        fn dto_add() {
            run_case(SETUP, project(), Case { name: "dto_add", args: &["generate", "dto"], stdin: format!("{ENTITY}\n{MODULE}\n4\n") });
        }

        #[test]
        fn entity() {
            run_case(SETUP, project(), Case { name: "entity", args: &["generate", "entity"], stdin: format!("{TABLE}\n{ENTITY}\n{MODULE}\n") });
        }

        #[test]
        fn job() {
            run_case(SETUP, project(), Case { name: "job", args: &["generate", "job"], stdin: format!("{ENTITY}\n{MODULE}\n") });
        }

        #[test]
        fn listing() {
            run_case(SETUP, project(), Case { name: "listing", args: &["generate", "listing"], stdin: named_entity("") });
        }

        #[test]
        fn module() {
            run_case(SETUP, project(), Case { name: "module", args: &["generate", "module"], stdin: format!("{MODULE}\n") });
        }

        #[test]
        fn processor() {
            run_case(SETUP, project(), Case { name: "processor", args: &["generate", "processor"], stdin: named_entity("") });
        }

        #[test]
        fn subscriber() {
            run_case(SETUP, project(), Case { name: "subscriber", args: &["generate", "subscriber"], stdin: named_entity("") });
        }
    };
}

/// (a) Legacy project, no `.ncli.json`. Output must never change: these
/// golden files were captured from ncli 0.1.6 before any refactoring.
mod legacy {
    use super::*;
    const SETUP: &str = "legacy";
    fn project() -> Project {
        Project::new(Kind::Legacy)
    }
    cases!();
}

/// (b) Package-based project (`@lumivyatechnology/nest-core` in
/// package.json), no `.ncli.json`: core symbols come from the package and
/// scopes default to business + user, built with `OwnershipScope.for()`.
mod package {
    use super::*;
    const SETUP: &str = "package";
    fn project() -> Project {
        Project::new(Kind::Package)
    }
    cases!();
}

/// (c) Package-based project with `.ncli.json` configuring `tenant` + `user`
/// scopes and an extra `TenancyModule` import
/// (tests/fixtures/config/tenant.ncli.json).
mod package_tenant {
    use super::*;
    const SETUP: &str = "package_tenant";
    fn project() -> Project {
        let project = Project::new(Kind::Package);
        let config = common::manifest_dir().join("tests/fixtures/config/tenant.ncli.json");
        project.write(".ncli.json", &std::fs::read_to_string(config).unwrap());
        project
    }
    cases!();
}
