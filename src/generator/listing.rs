use anyhow::{Context, Result};
use colored::*;
use std::{fs, path::Path};

use crate::{
    generator::{
        module,
        utility::{get_file_name, get_relative_path, prompt, EntitySpec},
    },
    project::Project,
};

const LISTING_STUB: &str = include_str!("../../templates/process.list.stub");

pub fn run(
    project: &Project,
    listing_name: Option<&str>,
    module_name: Option<&str>,
    entity_spec: EntitySpec,
) -> Result<()> {
    let listing_name = match listing_name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => prompt("Enter listing name:")?,
    };
    let entity_name = match entity_spec.name {
        Some(ref name) if !name.is_empty() => name.clone(),
        _ => prompt("Enter entity name:")?,
    };
    let module_name = match module_name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => prompt("Enter module name:")?,
    };

    module::run(project, Some(&module_name))?;

    let cwd =
        std::env::current_dir().with_context(|| "Failed to get current working directory".red())?;
    let src_path = cwd.join("src");

    generate_listing(
        project,
        &listing_name,
        &ListingContext { entity_name: &entity_name, module_name: &module_name, src_path: &src_path },
    )?;

    Ok(())
}

struct ListingContext<'a> {
    entity_name: &'a str,
    module_name: &'a str,
    src_path: &'a std::path::Path,
}

fn generate_listing(project: &Project, name: &str, ctx: &ListingContext<'_>) -> Result<()> {
    let listing_file_name = get_file_name(name);
    let entity_file_name = get_file_name(ctx.entity_name);
    let listing_dir = ctx.src_path.join(ctx.module_name).join("libraries");
    let listing_file = listing_dir.join(format!("process.{listing_file_name}.list.ts"));

    if listing_file.exists() {
        return Ok(());
    }

    fs::create_dir_all(&listing_dir).with_context(|| {
        format!(
            "Failed to create listing directory at {}",
            get_relative_path(&listing_dir)
        )
        .red()
    })?;

    let mut imports = project.imports(Path::new(ctx.module_name).join("libraries"));
    imports.core(&["ListConfigOptionsDto", "OwnershipScope", "ProcessCommonList"])?;

    let content = imports
        .fill(LISTING_STUB)
        .replace("{{ListingName}}", name)
        .replace("{{EntityName}}", ctx.entity_name)
        .replace("{{listing_file}}", &listing_file_name)
        .replace("{{entity_file}}", &entity_file_name);

    fs::write(&listing_file, content).with_context(|| {
        format!(
            "Failed to write listing file at {}",
            get_relative_path(&listing_file)
        )
        .red()
    })?;

    println!(
        "{} {}",
        "✔ Listing created:".green(),
        get_relative_path(&listing_file)
    );

    Ok(())
}
