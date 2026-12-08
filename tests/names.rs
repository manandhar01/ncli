//! Resource names are normalized to PascalCase: `artwork`, `art-work`,
//! `art_work` and `ArtWork` must generate exactly what the PascalCase
//! spelling generates, for every generator.

#![cfg(unix)]

mod common;

use std::fs;

use common::{Kind, Project, Tree};

const MODULE: &str = "inventory";

/// A PascalCase name and other spellings that must normalize to it.
const SPELLINGS: &[(&str, &[&str])] = &[
    ("Artwork", &["artwork"]),
    ("ArtWork", &["art-work", "art_work", "artWork", "Art-Work"]),
    ("ItemCategory", &["item-category", "item_category", "itemCategory"]),
];

/// `generate <target>` and its prompt answers for a given name.
fn generators(name: &str) -> Vec<(&'static str, String)> {
    let named = format!("{name}\n{name}\n{MODULE}\n");
    vec![
        // table, entity, module, controller? scope listing? processor? route
        ("all", format!("things\n{name}\n{MODULE}\n\n\n\n\n\n")),
        ("controller", format!("{named}\n\n")),
        ("service", format!("{named}\n")),
        ("dto", format!("{name}\n{MODULE}\n1\n")),
        ("dto", format!("{name}\n{MODULE}\n2\n")),
        ("dto", format!("{name}\n{MODULE}\n3\n")),
        ("dto", format!("{name}\n{MODULE}\n4\n")),
        ("entity", format!("things\n{name}\n{MODULE}\n")),
        ("job", format!("{name}\n{MODULE}\n")),
        ("listing", named.clone()),
        ("processor", named.clone()),
        ("subscriber", named),
    ]
}

fn generate(kind: Kind, target: &str, stdin: &str) -> Tree {
    let project = Project::new(kind);
    project.run_ok(&["generate", target], stdin);
    project.src_files()
}

/// Every (generator, PascalCase name, other spelling) to compare, as
/// `(target, label, PascalCase answers, other answers)`.
fn comparisons() -> Vec<(&'static str, String, String, String)> {
    SPELLINGS
        .iter()
        .flat_map(|(pascal, others)| others.iter().map(move |other| (*pascal, *other)))
        .flat_map(|(pascal, other)| {
            generators(pascal).into_iter().zip(generators(other)).map(
                move |((target, expected), (_, actual))| {
                    (target, format!("`generate {target}` with {other:?} vs {pascal:?}"), expected, actual)
                },
            )
        })
        .collect()
}

fn assert_same_tree(label: &str, expected: &Tree, actual: &Tree) {
    assert_eq!(
        actual.keys().collect::<Vec<_>>(),
        expected.keys().collect::<Vec<_>>(),
        "{label}: file set differs"
    );
    for (path, bytes) in expected {
        let got = &actual[path];
        assert!(
            got == bytes,
            "{label}: {} differs\n{}",
            path.display(),
            String::from_utf8_lossy(got)
        );
    }
}

fn assert_same_output(kind: Kind) {
    for (target, label, expected_stdin, actual_stdin) in comparisons() {
        let expected = generate(kind, target, &expected_stdin);
        let actual = generate(kind, target, &actual_stdin);
        assert_same_tree(&label, &expected, &actual);
    }
}

#[test]
fn spellings_match_pascal_case_in_legacy_projects() {
    assert_same_output(Kind::Legacy);
}

#[test]
fn spellings_match_pascal_case_in_package_projects() {
    assert_same_output(Kind::Package);
}

#[test]
fn lowercase_name_produces_valid_class_names() {
    let project = Project::new(Kind::Package);
    project.run_ok(&["generate", "all"], &format!("artworks\nartwork\n{MODULE}\n\n\n\n\n\n"));
    let read = |rel: &str| fs::read_to_string(project.path().join("src").join(rel)).unwrap();

    let controller = read("inventory/controllers/business.artwork.controller.ts");
    assert!(controller.contains("export class BusinessArtworkController {"), "{controller}");
    assert!(controller.contains("@Controller('business/artworks')"), "{controller}");
    assert!(controller.contains("private readonly businessArtworkService: BusinessArtworkService,"));
    assert!(controller.contains("artworkFindConfig(OwnershipScope"), "{controller}");

    let entity = read("inventory/entities/artwork.entity.ts");
    assert!(entity.contains("export class ArtworkEntity extends CommonEntity {}"), "{entity}");
    let dto = read("inventory/dtos/add.artwork.dto.ts");
    assert!(dto.contains("export class AddArtworkDto"), "{dto}");
}

#[test]
fn multi_word_spellings_get_dotted_file_names() {
    let project = Project::new(Kind::Package);
    project.run_ok(&["generate", "entity"], &format!("art_works\nart_work\n{MODULE}\n"));
    let entity =
        fs::read_to_string(project.path().join("src/inventory/entities/art.work.entity.ts")).unwrap();
    assert!(entity.contains("export class ArtWorkEntity extends CommonEntity {}"), "{entity}");
}

#[test]
fn invalid_names_are_rejected() {
    let project = Project::new(Kind::Package);
    let out = project.run(&["generate", "entity"], &format!("things\nart.work\n{MODULE}\n"));
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(!out.status.success(), "{stderr}");
    assert!(stderr.contains("Invalid name \"art.work\""), "{stderr}");
    assert!(!project.path().join("src/inventory").exists(), "nothing should be generated");
}
