//! Controller routes: `@Controller('<scope route><resource path>')`.
//!
//! Goldens hold only the generated controllers, under `tests/golden/routes/`.

#![cfg(unix)]

mod common;

use common::{assert_golden, Kind, Project, Tree};

/// One `business` scope with an empty route, like inventory-management.
const EMPTY_ROUTE: &str = r#"{
  "scopes": [
    {
      "name": "business",
      "route": "",
      "column": "business_id",
      "accessService": {
        "class": "BusinessAccessService",
        "path": "business/services/business.access.service"
      }
    }
  ]
}"#;

fn controllers(project: &Project) -> Tree {
    project
        .src_files()
        .into_iter()
        .filter(|(path, _)| path.parent().is_some_and(|dir| dir.ends_with("controllers")))
        .collect()
}

fn controller(project: &Project, rel: &str) -> String {
    std::fs::read_to_string(project.path().join("src").join(rel)).unwrap()
}

#[test]
fn legacy_scopes_get_their_resource_path() {
    // No config: business/ and user/ prefixes, plural kebab-case resource.
    let project = Project::new(Kind::Legacy);
    let out = project.run_ok(
        &["generate", "controller"],
        "TransactionCategory\nTransactionCategory\nexpense\n\n\n",
    );
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert!(stdout.contains("Route path [transaction-categories]:"), "{stdout}");
    assert_golden("routes/legacy_transaction_category", &controllers(&project));
}

#[test]
fn empty_scope_route_gives_just_the_resource_path() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", EMPTY_ROUTE);
    project.run_ok(&["generate", "controller"], "Item\nItem\ninventory\n\n");
    assert_golden("routes/package_empty_route", &controllers(&project));
}

#[test]
fn route_path_can_be_overridden() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", EMPTY_ROUTE);
    project.run_ok(&["generate", "controller"], "Item\nItem\ninventory\n/stock-items/\n");
    let source = controller(&project, "inventory/controllers/business.item.controller.ts");
    assert!(source.contains("@Controller('stock-items')"), "{source}");
}

#[test]
fn route_without_trailing_slash_still_gets_one() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", &EMPTY_ROUTE.replace(r#""route": """#, r#""route": "business""#));
    project.run_ok(&["generate", "controller"], "Transaction\nTransaction\nexpense\n\n");
    let source = controller(&project, "expense/controllers/business.transaction.controller.ts");
    assert!(source.contains("@Controller('business/transactions')"), "{source}");
}

#[test]
fn generate_all_asks_for_the_route_path_last() {
    // table, entity, module, controller?, scope, listing?, processor?, route path
    let project = Project::new(Kind::Legacy);
    project.run_ok(
        &["generate", "all"],
        "vendor_accounts\nVendorAccount\nexpense\ny\n1\nn\nn\naccounts\n",
    );
    let source = controller(&project, "expense/controllers/business.vendor.account.controller.ts");
    assert!(source.contains("@Controller('business/accounts')"), "{source}");
    let user = project.path().join("src/expense/controllers/user.vendor.account.controller.ts");
    assert!(!user.exists(), "only the first scope was chosen");
}

#[test]
fn route_path_with_quotes_is_rejected() {
    let project = Project::new(Kind::Package);
    project.write(".ncli.json", EMPTY_ROUTE);
    let out = project.run(&["generate", "controller"], "Item\nItem\ninventory\nit'ems\n");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("Route path must not contain quotes"), "{stderr}");
}
