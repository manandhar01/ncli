use core::option::Option::Some;

use crate::cli::{GenerateCommand, GenerateTarget};
use crate::generator::{
    controller::{self, ControllerSpec},
    dto, entity, job, listing, module, processor, scope, service, subscriber,
    utility::{prompt, resource_name, DtoSpec, EntitySpec},
};
use crate::project::Project;
use anyhow::Result;
use colored::*;

pub fn handle(cmd: GenerateCommand) -> Result<()> {
    let project = Project::load(&std::env::current_dir()?)?;
    let project = &project;

    match cmd.target {
        GenerateTarget::Controller => {
            controller::run(
                project,
                None,
                None,
                ControllerSpec { entity: EntitySpec { name: None, entity_type: None }, route_path: None },
            )?
        }
        GenerateTarget::Dto => dto::run(project, None, None, DtoSpec { dto_type: None })?,
        GenerateTarget::Entity => entity::run(project, None, None, None)?,
        GenerateTarget::Job => job::run(project, None, None, None)?,
        GenerateTarget::Listing => {
            listing::run(project, None, None, EntitySpec { name: None, entity_type: None })?
        }
        GenerateTarget::Module => module::run(project, None)?,
        GenerateTarget::Processor => {
            processor::run(project, None, None, EntitySpec { name: None, entity_type: None })?
        }
        GenerateTarget::Service => {
            service::run(project, None, None, EntitySpec { name: None, entity_type: None })?
        }
        GenerateTarget::Subscriber => subscriber::run(project, None, None, None)?,
        GenerateTarget::All => generate_all(project)?,
    }
    Ok(())
}

struct AllContext {
    table_name: String,
    entity_name: String,
    module_name: String,
}

struct ControllerOptions {
    generate_listing: bool,
    generate_processor: bool,
    entity_type: String,
    route_path: String,
}

fn prompt_required(msg: &str, field: &str) -> Result<String> {
    let value = prompt(msg)?;
    if value.trim().is_empty() {
        eprintln!(
            "\n{}\n",
            format!("✖ Error: {field} is a mandatory field.").red().bold()
        );
        std::process::exit(1);
    }
    Ok(value)
}

fn collect_all_context() -> Result<AllContext> {
    Ok(AllContext {
        table_name: prompt_required("Enter table name:", "Table name")?,
        entity_name: resource_name(Some(&prompt_required("Enter entity name:", "Entity name")?), "")?,
        module_name: prompt_required("Enter module name:", "Module name")?,
    })
}

fn prompt_yes_no(msg: &str) -> Result<bool> {
    let input = prompt(msg)?;
    Ok(input.trim().is_empty() || input.trim().eq_ignore_ascii_case("y"))
}

fn collect_controller_options(project: &Project, ctx: &AllContext) -> Result<ControllerOptions> {
    let entity_type = scope::prompt_choice(project)?;
    Ok(ControllerOptions {
        generate_listing: prompt_yes_no("Generate listing? (Y/n):")?,
        generate_processor: prompt_yes_no("Generate processor? (Y/n):")?,
        entity_type,
        route_path: controller::prompt_route_path(&ctx.entity_name)?,
    })
}

fn generate_core(project: &Project, ctx: &AllContext) -> Result<()> {
    module::run(project, Some(&ctx.module_name))?;
    entity::run(project, Some(&ctx.table_name), Some(&ctx.entity_name), Some(&ctx.module_name))?;
    job::run(project, Some(&ctx.entity_name), Some(&ctx.module_name), Some(&ctx.entity_name))?;
    subscriber::run(project, Some(&ctx.entity_name), Some(&ctx.entity_name), Some(&ctx.module_name))?;
    Ok(())
}

enum ChildResource {
    Listing,
    Processor,
}

fn generate_child_resource(project: &Project, ctx: &AllContext, resource: ChildResource, entity_type: &str) -> Result<()> {
    type RunFn = fn(&Project, Option<&str>, Option<&str>, EntitySpec) -> Result<()>;
    let (dto_type, run): (&str, RunFn) = match resource {
        ChildResource::Listing => ("list.filter", listing::run),
        ChildResource::Processor => ("add", processor::run),
    };
    dto::run(project, 
        Some(&ctx.entity_name),
        Some(&ctx.module_name),
        DtoSpec { dto_type: Some(dto_type.to_string()) },
    )?;
    run(
        project,
        Some(&ctx.entity_name),
        Some(&ctx.module_name),
        EntitySpec { name: Some(ctx.entity_name.clone()), entity_type: Some(entity_type.to_string()) },
    )
}

fn generate_controller_resources(project: &Project, ctx: &AllContext, opts: &ControllerOptions) -> Result<()> {
    controller::run(project, 
        Some(&ctx.entity_name),
        Some(&ctx.module_name),
        ControllerSpec {
            entity: EntitySpec {
                name: Some(ctx.entity_name.clone()),
                entity_type: Some(opts.entity_type.clone()),
            },
            route_path: Some(opts.route_path.clone()),
        },
    )?;
    dto::run(project, 
        Some(&ctx.entity_name),
        Some(&ctx.module_name),
        DtoSpec {
            dto_type: Some("find".to_string()),
        },
    )?;
    service::run(project, 
        Some(&ctx.entity_name),
        Some(&ctx.module_name),
        EntitySpec {
            name: Some(ctx.entity_name.clone()),
            entity_type: Some(opts.entity_type.clone()),
        },
    )?;
    if opts.generate_listing {
        generate_child_resource(project, ctx, ChildResource::Listing, &opts.entity_type)?;
    }
    if opts.generate_processor {
        generate_child_resource(project, ctx, ChildResource::Processor, &opts.entity_type)?;
    }
    Ok(())
}

fn generate_all(project: &Project) -> Result<()> {
    let ctx = collect_all_context()?;

    let generate_controller = prompt_yes_no("Generate controller? (Y/n):")?;
    let opts = if generate_controller { Some(collect_controller_options(project, &ctx)?) } else { None };

    generate_core(project, &ctx)?;

    if let Some(opts) = opts {
        generate_controller_resources(project, &ctx, &opts)?;
    }

    Ok(())
}
