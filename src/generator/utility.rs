use anyhow::Result;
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
