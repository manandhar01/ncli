use anyhow::{Context, Result};
use colored::*;
use std::{fs, path::Path};

use crate::{
    generator::{
        find_config, module, scope,
        utility::{get_file_name, get_relative_path, prompt, to_camel_case, EntitySpec},
    },
    project::{Project, Scope},
};

const CONTROLLER_STUB: &str = include_str!("../../templates/controller.stub");

pub fn run(
    project: &Project,
    controller_name: Option<&str>,
    module_name: Option<&str>,
    entity_spec: EntitySpec,
) -> Result<()> {
    let controller_name = match controller_name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => prompt("Enter controller name:")?,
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

    find_config::run(project, Some(&controller_name), Some(&module_name), Some(&entity_name))?;

    for scope in scopes {
        generate_controller(
            project,
            &controller_name,
            scope,
            &ControllerContext { entity_name: &entity_name, module_name: &module_name, src_path: &src_path },
        )?;
    }

    Ok(())
}

struct ControllerContext<'a> {
    entity_name: &'a str,
    module_name: &'a str,
    src_path: &'a std::path::Path,
}

fn generate_controller(
    project: &Project,
    name: &str,
    scope: &Scope,
    ctx: &ControllerContext<'_>,
) -> Result<()> {
    let controller_file_name = get_file_name(name);
    let entity_file_name = get_file_name(ctx.entity_name);
    let controller_dir = ctx.src_path.join(ctx.module_name).join("controllers");
    let scope_file = scope.file_prefix();
    let controller_file =
        controller_dir.join(format!("{scope_file}{controller_file_name}.controller.ts"));

    if controller_file.exists() {
        return Ok(());
    }

    let mut imports = project.imports(Path::new(ctx.module_name).join("controllers"));
    imports
        .core(&["CommonParamDto", "OwnershipScope", "ProcessCommonFind"])?
        .add(&scope.access_class, &scope.access_origin)?;

    fs::create_dir_all(&controller_dir).with_context(|| {
        format!(
            "Failed to create controller directory at {}",
            get_relative_path(&controller_dir)
        )
        .red()
    })?;

    let name_camel = to_camel_case(name);

    let content = imports
        .fill(CONTROLLER_STUB)
        .replace("{{scope_expr}}", &project.scope_expr(scope))
        .replace("{{access_property}}", &scope.access_property())
        .replace("{{access_method}}", &scope.access_method)
        .replace("{{AccessClass}}", &scope.access_class)
        .replace("{{scope_var}}", &scope.variable)
        .replace("{{scope_camel}}", &scope.camel())
        .replace("{{ScopeClass}}", &scope.class_prefix())
        .replace("{{scope_file}}", &scope_file)
        .replace("{{route}}", &scope.route)
        .replace("{{ControllerName}}", name)
        .replace("{{EntityName}}", ctx.entity_name)
        .replace("{{controller_file}}", &controller_file_name)
        .replace("{{entity_file}}", &entity_file_name)
        .replace("{{name_camel}}", &name_camel);

    fs::write(&controller_file, content).with_context(|| {
        format!(
            "Failed to write controller file at {}",
            get_relative_path(&controller_file)
        )
        .red()
    })?;

    println!(
        "{} {}",
        "✔ Controller created:".green(),
        get_relative_path(&controller_file)
    );

    Ok(())
}
