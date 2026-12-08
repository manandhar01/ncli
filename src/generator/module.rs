use anyhow::{Context, Result};
use colored::*;
use std::{fs, path::Path};

use crate::{
    generator::utility::{capitalize_first, get_relative_path, prompt},
    project::{CoreSource, Origin, Project},
};

const MODULE_STUB: &str = include_str!("../../templates/module.stub");

/// Indent of `imports:` inside `@Module({ ... })`.
const INDENT: &str = "    ";

pub fn run(project: &Project, module_name: Option<&str>) -> Result<()> {
    let module_name = match module_name {
        Some(name) if !name.is_empty() => name.to_string(),
        _ => prompt("Enter module name:")?,
    };

    let cwd =
        std::env::current_dir().with_context(|| "Failed to get current working directory".red())?;
    let src_path = cwd.join("src");
    let module_dir = src_path.join(&module_name);

    if !module_dir.exists() {
        fs::create_dir_all(&module_dir).with_context(|| {
            format!(
                "Failed to create module directory at {}",
                get_relative_path(&module_dir)
            )
            .red()
        })?;

        create_module_file(project, &src_path, &module_name)?;
    } else {
        let module_file = module_dir.join(format!("{module_name}.module.ts"));

        if !module_file.exists() {
            create_module_file(project, &src_path, &module_name)?;
        }
    }

    Ok(())
}

/// Modules every generated module imports, in `imports: [...]` order.
/// Legacy projects import their local Common/Business/User modules. In
/// package mode `CoreModule.forRoot()` is global, so nothing is needed.
/// Either way, `.ncli.json` -> `module.imports` is appended.
fn module_imports(project: &Project) -> Vec<(String, Origin)> {
    let mut list = match project.core() {
        CoreSource::Local => vec![
            ("CommonModule".to_string(), Origin::Core),
            ("BusinessModule".to_string(), Origin::Src("business/business.module".into())),
            ("UserModule".to_string(), Origin::Core),
        ],
        CoreSource::Package(_) => vec![],
    };
    for extra in project.module_imports() {
        if !list.iter().any(|(name, _)| *name == extra.name) {
            list.push((extra.name.clone(), extra.origin.clone()));
        }
    }
    list
}

/// `imports: [...]`, on one line when it fits prettier's print width.
fn render_imports_array(items: &[String]) -> String {
    let one_line = format!("imports: [{}],", items.join(", "));
    if INDENT.len() + one_line.len() <= 80 {
        return one_line;
    }
    let body: String = items.iter().map(|i| format!("{INDENT}{INDENT}{i},\n")).collect();
    format!("imports: [\n{body}{INDENT}],")
}

fn create_module_file(project: &Project, src_path: &Path, module_name: &str) -> Result<()> {
    let module_dir = src_path.join(module_name);
    let dest_path = module_dir.join(format!("{module_name}.module.ts"));
    let module_var = capitalize_first(module_name);

    let extra = module_imports(project);
    let mut imports = project.imports(module_name);
    for (name, origin) in &extra {
        imports.add(name, origin)?;
    }

    let mut array = vec!["TypeOrmModule.forFeature(entities)".to_string()];
    array.extend(extra.iter().map(|(name, _)| name.clone()));

    let content = imports
        .fill(MODULE_STUB)
        .replace("{{module_imports}}", &render_imports_array(&array))
        .replace("{{ModuleName}}", module_name)
        .replace("{{ModuleVar}}", &module_var);

    fs::write(&dest_path, content).with_context(|| {
        format!(
            "Failed to write module file at {}",
            get_relative_path(&dest_path)
        )
        .red()
    })?;

    println!(
        "{} {}",
        "✔ Created module file:".green(),
        get_relative_path(&dest_path)
    );

    Ok(())
}
