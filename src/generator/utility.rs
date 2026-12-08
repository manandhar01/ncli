use anyhow::{bail, Result};
use colored::*;
use std::{
    io::{self, Write},
    path::{Path, PathBuf},
};

/// Groups the entity name and entity type for generator functions.
pub struct EntitySpec {
    pub name: Option<String>,
    pub entity_type: Option<String>,
}

/// Groups the DTO type for DTO generator functions.
pub struct DtoSpec {
    pub dto_type: Option<String>,
}

pub fn prompt(msg: &str) -> Result<String> {
    print!("{} ", msg.cyan());
    io::stdout().flush()?;
    let mut input = String::new();
    io::stdin().read_line(&mut input)?;
    Ok(input.trim().to_string())
}

/// PascalCase class part of a resource name: `artwork` -> `Artwork`,
/// `art-work`, `art_work` and `ArtWork` -> `ArtWork`. Each `-`/`_`/space
/// separated word gets an uppercase first letter; the rest is kept, so a
/// PascalCase name comes back unchanged. The camelCase variable part
/// ([`to_camel_case`]) and dotted file part ([`get_file_name`]) are derived
/// from the result.
pub fn to_pascal_case(name: &str) -> String {
    name.split(['-', '_', ' '])
        .map(capitalize_first)
        .collect()
}

/// A resource name (entity, controller, service, DTO, ...): `given` if set,
/// otherwise the answer to `msg`, normalized with [`to_pascal_case`].
pub fn resource_name(given: Option<&str>, msg: &str) -> Result<String> {
    let raw = match given {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => prompt(msg)?,
    };
    let name = to_pascal_case(raw.trim());
    let mut chars = name.chars();
    let valid = chars.next().is_some_and(|c| c.is_ascii_alphabetic())
        && chars.all(|c| c.is_ascii_alphanumeric());
    if !valid {
        bail!(
            "Invalid name {raw:?}: use letters and digits, with words optionally \
             separated by `-` or `_` (e.g. `ItemCategory`, `item-category`)"
        );
    }
    Ok(name)
}

pub fn to_camel_case(name: &str) -> String {
    let mut chars = name.chars();
    match chars.next() {
        None => String::new(),
        Some(f) => f.to_lowercase().collect::<String>() + chars.as_str(),
    }
}

pub fn capitalize_first(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
    }
}

pub fn get_file_name(name: &str) -> String {
    let mut result = String::new();

    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() {
            if i != 0 {
                result.push('.');
            }
            result.extend(c.to_lowercase());
        } else {
            result.push(c);
        }
    }

    result
}

/// `TransactionCategory` -> `transaction-category`.
pub fn to_kebab_case(name: &str) -> String {
    get_file_name(name).replace('.', "-")
}

/// English plural of one lowercase word, by simple suffix rules:
/// consonant + `y` -> `ies`; `s`/`x`/`z`/`ch`/`sh` -> `es`; otherwise `s`.
pub fn pluralize(word: &str) -> String {
    if let Some(stem) = word.strip_suffix('y')
        && stem.chars().last().is_some_and(|c| !"aeiou".contains(c))
    {
        return format!("{stem}ies");
    }
    if ["s", "x", "z", "ch", "sh"].iter().any(|end| word.ends_with(end)) {
        return format!("{word}es");
    }
    format!("{word}s")
}

/// Default controller path for a resource: its kebab-case plural.
/// `TransactionCategory` -> `transaction-categories`, `Party` -> `parties`.
pub fn resource_path(name: &str) -> String {
    let kebab = to_kebab_case(name);
    match kebab.rsplit_once('-') {
        Some((head, last)) => format!("{head}-{}", pluralize(last)),
        None => pluralize(&kebab),
    }
}

pub fn get_relative_path(path: &Path) -> String {
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let src_path = cwd.join("src");

    path.strip_prefix(&src_path)
        .map(|p| format!("src/{}", p.display()))
        .unwrap_or_else(|_| path.display().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pluralize_follows_simple_english_rules() {
        let cases = [
            ("category", "categories"),
            ("party", "parties"),
            ("box", "boxes"),
            ("branch", "branches"),
            ("status", "statuses"),
            ("item", "items"),
            ("day", "days"),
            ("key", "keys"),
            ("buzz", "buzzes"),
            ("wish", "wishes"),
            ("unit", "units"),
        ];
        for (word, plural) in cases {
            assert_eq!(pluralize(word), plural, "{word}");
        }
    }

    #[test]
    fn pascal_case_accepts_common_spellings() {
        for input in ["artwork", "Artwork"] {
            assert_eq!(to_pascal_case(input), "Artwork", "{input}");
        }
        for input in ["art-work", "art_work", "ArtWork", "art work", "Art-Work"] {
            assert_eq!(to_pascal_case(input), "ArtWork", "{input}");
        }
        for input in ["ItemCategory", "Item", "VendorAccount2"] {
            assert_eq!(to_pascal_case(input), input, "PascalCase is unchanged");
        }
    }

    #[test]
    fn name_parts_derive_from_pascal_case() {
        let parts = |input: &str| {
            let pascal = to_pascal_case(input);
            (to_camel_case(&pascal), get_file_name(&pascal), pascal)
        };
        assert_eq!(parts("artwork"), ("artwork".into(), "artwork".into(), "Artwork".into()));
        for input in ["art-work", "art_work", "ArtWork"] {
            assert_eq!(parts(input), ("artWork".into(), "art.work".into(), "ArtWork".into()));
        }
    }

    #[test]
    fn resource_name_rejects_non_identifiers() {
        for bad in ["9lives", "art.work", "art/work", "-", "émile"] {
            assert!(resource_name(Some(bad), "").is_err(), "{bad}");
        }
        assert_eq!(resource_name(Some("item_category"), "").unwrap(), "ItemCategory");
    }

    #[test]
    fn resource_path_is_kebab_case_plural() {
        let cases = [
            ("Transaction", "transactions"),
            ("TransactionCategory", "transaction-categories"),
            ("VendorAccount", "vendor-accounts"),
            ("Party", "parties"),
            ("ItemCategory", "item-categories"),
            ("Unit", "units"),
        ];
        for (name, path) in cases {
            assert_eq!(resource_path(name), path, "{name}");
        }
    }
}
