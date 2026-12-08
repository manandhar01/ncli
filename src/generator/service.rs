use anyhow::{Context, Result};
use colored::*;
use std::fs;

use crate::{
    generator::{
        module, scope,
        utility::{get_file_name, get_relative_path, prompt, EntitySpec},
    },
    project::{Project, Scope},
};

const SERVICE_STUB: &str = include_str!("../../templates/service.stub");

pub fn run(
    project: &Project,
    service_name: Option<&str>,
    module_name: Option<&str>,
    entity_spec: EntitySpec,
) -> Result<()> {
    let service_name = match service_name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => prompt("Enter service name:")?,
    };
    let entity_name = match entity_spec.name {
        Some(ref name) if !name.is_empty() => name.clone(),
        _ => prompt("Enter entity name:")?,
    };
    let module_name = match module_name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => prompt("Enter module name:")?,
    };
    let scopes = scope::choose(project, entity_spec.entity_type.as_deref())?;

    module::run(project, Some(&module_name))?;

    let cwd =
        std::env::current_dir().with_context(|| "Failed to get current working directory".red())?;
    let src_path = cwd.join("src");

    for scope in scopes {
        generate_service(
            &service_name,
            scope,
            &ServiceContext { entity_name: &entity_name, module_name: &module_name, src_path: &src_path },
        )?;
    }

    Ok(())
}

struct ServiceContext<'a> {
    entity_name: &'a str,
    module_name: &'a str,
    src_path: &'a std::path::Path,
}

fn generate_service(name: &str, scope: &Scope, ctx: &ServiceContext<'_>) -> Result<()> {
    let service_file_name = get_file_name(name);
    let entity_file_name = get_file_name(ctx.entity_name);
    let service_dir = ctx.src_path.join(ctx.module_name).join("services");
    let service_file = service_dir.join(format!(
        "{}{service_file_name}.service.ts",
        scope.file_prefix()
    ));

    if service_file.exists() {
        return Ok(());
    }

    fs::create_dir_all(&service_dir).with_context(|| {
        format!(
            "Failed to create service directory at {}",
            get_relative_path(&service_dir)
        )
        .red()
    })?;

    let content = SERVICE_STUB
        .replace("{{ScopeClass}}", &scope.class_prefix())
        .replace("{{scope_var}}", &scope.variable)
        .replace("{{column}}", &scope.column)
        .replace("{{ServiceName}}", name)
        .replace("{{EntityName}}", ctx.entity_name)
        .replace("{{entity_file}}", &entity_file_name);

    fs::write(&service_file, content).with_context(|| {
        format!(
            "Failed to write service file at {}",
            get_relative_path(&service_file)
        )
        .red()
    })?;

    println!(
        "{} {}",
        "✔ Service created:".green(),
        get_relative_path(&service_file)
    );

    Ok(())
}
