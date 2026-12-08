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

fn run_case(setup: &str, case: &str, project: Project, args: &[&str], stdin: &str) {
    project.run_ok(args, stdin);
    assert_golden(&format!("{setup}/{case}"), &project.src_files());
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
            run_case(SETUP, "all_default", project(), &["generate"], &all("\n\n\n\n"));
        }

        #[test]
        fn all_first_scope() {
            run_case(SETUP, "all_first_scope", project(), &["generate", "all"], &all("y\n1\ny\ny\n"));
        }

        #[test]
        fn all_second_scope_no_children() {
            run_case(
                SETUP,
                "all_second_scope_no_children",
                project(),
                &["generate", "all"],
                &all("y\n2\nn\nn\n"),
            );
        }

        #[test]
        fn all_no_controller() {
            run_case(SETUP, "all_no_controller", project(), &["generate", "all"], &all("n\n"));
        }

        #[test]
        fn controller() {
            run_case(SETUP, "controller", project(), &["generate", "controller"], &named_entity("\n"));
        }

        #[test]
        fn service() {
            run_case(SETUP, "service", project(), &["generate", "service"], &named_entity("\n"));
        }

        #[test]
        fn dto_default() {
            run_case(SETUP, "dto_default", project(), &["generate", "dto"], &format!("{ENTITY}\n{MODULE}\n1\n"));
        }

        #[test]
        fn dto_find() {
            run_case(SETUP, "dto_find", project(), &["generate", "dto"], &format!("{ENTITY}\n{MODULE}\n2\n"));
        }

        #[test]
        fn dto_list_filter() {
            run_case(SETUP, "dto_list_filter", project(), &["generate", "dto"], &format!("{ENTITY}\n{MODULE}\n3\n"));
        }

        #[test]
        fn dto_add() {
            run_case(SETUP, "dto_add", project(), &["generate", "dto"], &format!("{ENTITY}\n{MODULE}\n4\n"));
        }

        #[test]
        fn entity() {
            run_case(SETUP, "entity", project(), &["generate", "entity"], &format!("{TABLE}\n{ENTITY}\n{MODULE}\n"));
        }

        #[test]
        fn job() {
            run_case(SETUP, "job", project(), &["generate", "job"], &format!("{ENTITY}\n{MODULE}\n"));
        }

        #[test]
        fn listing() {
            run_case(SETUP, "listing", project(), &["generate", "listing"], &named_entity(""));
        }

        #[test]
        fn module() {
            run_case(SETUP, "module", project(), &["generate", "module"], &format!("{MODULE}\n"));
        }

        #[test]
        fn processor() {
            run_case(SETUP, "processor", project(), &["generate", "processor"], &named_entity(""));
        }

        #[test]
        fn subscriber() {
            run_case(SETUP, "subscriber", project(), &["generate", "subscriber"], &named_entity(""));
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
