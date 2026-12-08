//! Per-project settings for `ncli generate`: where shared "core" symbols are
//! imported from and which ownership scopes controllers/services are built for.
//!
//! Legacy projects carry their own `src/common`, `src/user` and `src/business`;
//! package-based projects get the same symbols from `@lumivyatechnology/nest-core`.

use anyhow::{bail, Context, Result};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::{Component, Path, PathBuf},
};

use crate::generator::utility::{capitalize_first, get_file_name, to_camel_case};

pub const NEST_CORE_PACKAGE: &str = "@lumivyatechnology/nest-core";
pub const CONFIG_FILE: &str = ".ncli.json";

/// Prettier's default print width; longer import lines are wrapped like prettier would.
const PRINT_WIDTH: usize = 80;

/// Symbols the stubs (or `"path": "core"` in `.ncli.json`) can import from the
/// core source, with their file in a legacy project, relative to `src/`.
/// In package mode every one of them is exported from the package root.
const CORE_SYMBOLS: &[(&str, &str)] = &[
    ("Auth", "common/services/auth"),
    ("CommonEntity", "common/libraries/common.entity"),
    ("CommonFindDto", "common/dtos/common.find.dto"),
    ("CommonJob", "common/libraries/common.job"),
    ("CommonListFilterDto", "common/dtos/common.list.filter.dto"),
    ("CommonModule", "common/common.module"),
    ("CommonParamDto", "common/dtos/common.param.dto"),
    ("CommonSubscriber", "common/libraries/common.subscriber"),
    ("DatabaseEventDto", "common/dtos/database.event.dto"),
    ("FindConfigOptionsDto", "common/dtos/find.config.options.dto"),
    ("IdPayloadDto", "common/dtos/id.payload.dto"),
    ("ListConfigOptionsDto", "common/dtos/list.config.options.dto"),
    ("OwnerAccessService", "user/services/owner.access.service"),
    ("OwnershipScope", "common/libraries/ownership.scope"),
    ("ProcessCommonData", "common/libraries/process.common.data"),
    ("ProcessCommonFind", "common/libraries/process.common.find"),
    ("ProcessCommonList", "common/libraries/process.common.list"),
    ("QueueService", "common/services/queue.service"),
    ("UserModule", "user/user.module"),
];

fn legacy_core_path(symbol: &str) -> Option<&'static str> {
    CORE_SYMBOLS
        .iter()
        .find(|(name, _)| *name == symbol)
        .map(|(_, path)| *path)
}

/// Where core symbols are imported from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CoreSource {
    /// Each symbol from its own file under the project's `src/` (legacy layout).
    Local,
    /// Every symbol from the root of one npm package.
    Package(String),
}

/// Where an imported symbol lives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Origin {
    /// The core source: the package root, or the symbol's legacy file.
    Core,
    /// A file under `src/`, without extension, e.g. `business/business.module`.
    Src(String),
}

/// An ownership scope: who a record belongs to, and how a controller proves
/// the caller may act for that owner.
#[derive(Debug, Clone)]
pub struct Scope {
    /// Drives file and class names: `tenant` -> `tenant.item.controller.ts`,
    /// `TenantItemController`, `TenantItemService`.
    pub name: String,
    /// Local variable holding the validated owner, e.g. `tenant`.
    pub variable: String,
    /// Controller route prefix, e.g. `tenant/`.
    pub route: String,
    /// Column that stores the owner id, e.g. `tenant_id`.
    pub column: String,
    pub access_class: String,
    pub access_origin: Origin,
    pub access_method: String,
    /// The legacy `OwnershipScope` factory for the built-in scopes
    /// (`forBusiness` / `forOwner`); legacy projects have no `.for()`.
    legacy_factory: Option<&'static str>,
}

impl Scope {
    /// `Tenant`, for class names.
    pub fn class_prefix(&self) -> String {
        capitalize_first(&self.name)
    }

    /// `tenant`, for the injected service property.
    pub fn camel(&self) -> String {
        to_camel_case(&self.name)
    }

    /// `tenant.`, for file names.
    pub fn file_prefix(&self) -> String {
        format!("{}.", get_file_name(&self.name))
    }

    /// The scope's route prefix for `@Controller('{{route}}{{resource_path}}')`:
    /// empty, or ending in exactly one slash. `business` and `business/` both
    /// give `business/`; `""` and `"/"` give `""`.
    pub fn route_prefix(&self) -> String {
        match self.route.trim_end_matches('/') {
            "" => String::new(),
            prefix => format!("{prefix}/"),
        }
    }

    /// `tenantAccessService`, the constructor property for the access service.
    pub fn access_property(&self) -> String {
        to_camel_case(&self.access_class)
    }
}

/// The scopes ncli has always generated: business and user.
fn default_scopes() -> Vec<Scope> {
    vec![
        Scope {
            name: "business".into(),
            variable: "business".into(),
            route: "business/".into(),
            column: "business_id".into(),
            access_class: "BusinessAccessService".into(),
            access_origin: Origin::Src("business/services/business.access.service".into()),
            access_method: "validateAccess".into(),
            legacy_factory: Some("forBusiness"),
        },
        Scope {
            name: "user".into(),
            variable: "owner".into(),
            route: "user/".into(),
            column: "owner_id".into(),
            access_class: "OwnerAccessService".into(),
            access_origin: Origin::Core,
            access_method: "validateAccess".into(),
            legacy_factory: Some("forOwner"),
        },
    ]
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ConfigFile {
    #[serde(default)]
    imports: ImportsConfig,
    scopes: Option<Vec<ScopeConfig>>,
    #[serde(default)]
    module: ModuleConfig,
    #[serde(rename = "entityBase")]
    entity_base: Option<EntityBaseConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct EntityBaseConfig {
    class: Option<String>,
    path: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ImportsConfig {
    core: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ScopeConfig {
    name: String,
    column: Option<String>,
    route: Option<String>,
    variable: Option<String>,
    #[serde(rename = "accessService")]
    access_service: Option<AccessServiceConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct AccessServiceConfig {
    class: String,
    path: String,
    method: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModuleConfig {
    #[serde(default)]
    imports: Vec<ModuleImportConfig>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct ModuleImportConfig {
    name: String,
    path: String,
}

/// The class generated entities extend, from `.ncli.json` -> `entityBase`.
#[derive(Debug, Clone)]
pub struct EntityBase {
    pub class: String,
    pub origin: Origin,
}

impl Default for EntityBase {
    /// `CommonEntity` from the core source, as ncli has always generated.
    fn default() -> Self {
        Self { class: "CommonEntity".into(), origin: Origin::Core }
    }
}

fn parse_entity_base(raw: Option<EntityBaseConfig>) -> Result<EntityBase> {
    let Some(raw) = raw else {
        return Ok(EntityBase::default());
    };
    let class = raw.class.context("`entityBase` is missing `class`")?;
    let class = require_identifier(&class, "`entityBase.class`")?;
    let path = raw.path.context("`entityBase` is missing `path`")?;
    let origin = parse_origin(&path, "`entityBase.path`")?;
    if let Origin::Src(path) = &origin
        && path.ends_with(".entity")
    {
        bail!(
            "`entityBase.path` must not point at a `.entity.ts` file, got {path:?}: \
             `ncli sync` and TypeORM's entity glob would treat the base class as an \
             entity. Rename it, e.g. to `business.scoped.ts`."
        );
    }
    Ok(EntityBase { class, origin })
}

/// A module every generated `*.module.ts` imports, from `.ncli.json`.
#[derive(Debug, Clone)]
pub struct ModuleImport {
    pub name: String,
    pub origin: Origin,
}

fn is_identifier(s: &str) -> bool {
    let mut chars = s.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_' || c == '$')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '$')
}

fn require_identifier(value: &str, what: &str) -> Result<String> {
    let value = value.trim();
    if !is_identifier(value) {
        bail!("{what} must be a valid identifier, got {value:?}");
    }
    Ok(value.to_string())
}

/// `a/b/c`: no leading `/`, no empty, `.` or `..` segments.
fn is_plain_relative(path: &str) -> bool {
    path.split('/').all(|seg| !matches!(seg, "" | "." | ".."))
}

/// `"core"` -> the core source; anything else is a file under `src/`.
fn parse_origin(path: &str, what: &str) -> Result<Origin> {
    let path = path.trim();
    if path == "core" {
        return Ok(Origin::Core);
    }
    let path = path.strip_prefix("./").unwrap_or(path);
    let path = path.strip_suffix(".ts").unwrap_or(path);
    if path.is_empty() {
        bail!("{what} must not be empty");
    }
    if !is_plain_relative(path) {
        bail!("{what} must be a path inside src/ like \"tenancy/tenancy.module\", got {path:?}");
    }
    if path.starts_with("src/") {
        bail!("{what} is relative to src/; drop the leading \"src/\" from {path:?}");
    }
    Ok(Origin::Src(path.to_string()))
}

fn parse_scope(raw: ScopeConfig) -> Result<Scope> {
    let name = require_identifier(&raw.name, "scope `name`")?;
    if name == crate::generator::scope::ALL || name == "both" {
        bail!("scope name `{name}` is reserved for \"every scope\" in the prompt");
    }
    let what = |field: &str| format!("scope `{name}`: `{field}`");

    let column = raw
        .column
        .with_context(|| format!("scope `{name}` is missing `column`"))?;
    let column = require_identifier(&column, &what("column"))?;

    let variable = match raw.variable {
        Some(v) => require_identifier(&v, &what("variable"))?,
        None => to_camel_case(&name),
    };

    let route = raw.route.unwrap_or_else(|| format!("{name}/"));
    if route.contains('\'') || route.contains('\\') {
        bail!("{} must not contain quotes or backslashes", what("route"));
    }

    let access = raw
        .access_service
        .with_context(|| format!("scope `{name}` is missing `accessService`"))?;
    let access_class = require_identifier(&access.class, &what("accessService.class"))?;
    let access_origin = parse_origin(&access.path, &what("accessService.path"))?;
    let access_method = match access.method {
        Some(m) => require_identifier(&m, &what("accessService.method"))?,
        None => "validateAccess".to_string(),
    };

    Ok(Scope {
        name,
        variable,
        route,
        column,
        access_class,
        access_origin,
        access_method,
        legacy_factory: None,
    })
}

fn parse_scopes(raw: Option<Vec<ScopeConfig>>) -> Result<Vec<Scope>> {
    let Some(raw) = raw else {
        return Ok(default_scopes());
    };
    if raw.is_empty() {
        bail!("`scopes` must list at least one scope (or be left out for business + user)");
    }
    let scopes = raw.into_iter().map(parse_scope).collect::<Result<Vec<_>>>()?;

    let mut seen = BTreeSet::new();
    for scope in &scopes {
        // Two scopes with one file prefix would write the same files.
        if !seen.insert(scope.file_prefix()) {
            bail!("scope `{}` is listed more than once", scope.name);
        }
    }
    Ok(scopes)
}

fn parse_module_imports(raw: Vec<ModuleImportConfig>) -> Result<Vec<ModuleImport>> {
    let mut seen = BTreeSet::new();
    raw.into_iter()
        .map(|m| {
            let name = require_identifier(&m.name, "module import `name`")?;
            if !seen.insert(name.clone()) {
                bail!("module import `{name}` is listed more than once");
            }
            let origin = parse_origin(&m.path, &format!("module import `{name}`: `path`"))?;
            Ok(ModuleImport { name, origin })
        })
        .collect()
}

#[derive(Debug)]
pub struct Project {
    core: CoreSource,
    has_config: bool,
    scopes: Vec<Scope>,
    module_imports: Vec<ModuleImport>,
    entity_base: EntityBase,
}

impl Project {
    /// Read `.ncli.json` and `package.json` from the project root.
    pub fn load(root: &Path) -> Result<Self> {
        let config_path = root.join(CONFIG_FILE);
        let config = if config_path.exists() {
            let text = fs::read_to_string(&config_path)
                .with_context(|| format!("Failed to read {CONFIG_FILE}"))?;
            Some(
                serde_json::from_str::<ConfigFile>(&text)
                    .with_context(|| format!("Invalid {CONFIG_FILE}"))?,
            )
        } else {
            None
        };

        let core = match config.as_ref().and_then(|c| c.imports.core.as_deref()) {
            Some(source) => {
                let source = source.trim();
                if source.is_empty() {
                    bail!("Invalid {CONFIG_FILE}: `imports.core` must not be empty");
                }
                CoreSource::Package(source.to_string())
            }
            None if depends_on(root, NEST_CORE_PACKAGE)? => {
                CoreSource::Package(NEST_CORE_PACKAGE.to_string())
            }
            None => CoreSource::Local,
        };

        let has_config = config.is_some();
        let ConfigFile { scopes, module, entity_base, .. } = config.unwrap_or_default();
        let invalid = || format!("Invalid {CONFIG_FILE}");

        let project = Self {
            core,
            has_config,
            scopes: parse_scopes(scopes).with_context(invalid)?,
            module_imports: parse_module_imports(module.imports).with_context(invalid)?,
            entity_base: parse_entity_base(entity_base).with_context(invalid)?,
        };
        project.check_core_symbols().with_context(invalid)?;
        Ok(project)
    }

    /// Fail early, before writing anything, if a `"path": "core"` symbol
    /// can't be resolved (legacy projects only know the stubs' own symbols).
    fn check_core_symbols(&self) -> Result<()> {
        let scopes = self.scopes.iter().map(|s| (&s.access_class, &s.access_origin));
        let modules = self.module_imports.iter().map(|m| (&m.name, &m.origin));
        let base = std::iter::once((&self.entity_base.class, &self.entity_base.origin));
        for (symbol, origin) in scopes.chain(modules).chain(base) {
            self.specifier(symbol, origin, Path::new(""))?;
        }
        Ok(())
    }

    pub fn core(&self) -> &CoreSource {
        &self.core
    }

    pub fn scopes(&self) -> &[Scope] {
        &self.scopes
    }

    /// Extra modules from `.ncli.json` -> `module.imports`.
    pub fn module_imports(&self) -> &[ModuleImport] {
        &self.module_imports
    }

    /// The class generated entities extend: `entityBase`, or `CommonEntity`.
    pub fn entity_base(&self) -> &EntityBase {
        &self.entity_base
    }

    /// The expression that builds an `OwnershipScope` for `scope`, given the
    /// validated owner in `scope.variable`.
    pub fn scope_expr(&self, scope: &Scope) -> String {
        match scope.legacy_factory {
            // Legacy projects without a config keep the exact code they always got.
            Some(factory) if self.core == CoreSource::Local && !self.has_config => {
                format!("OwnershipScope.{factory}({})", scope.variable)
            }
            _ => format!("OwnershipScope.for('{}', {}.id)", scope.column, scope.variable),
        }
    }

    /// Start an import block for a file generated in `from_dir` (relative to `src/`).
    pub fn imports(&self, from_dir: impl Into<PathBuf>) -> Imports<'_> {
        Imports {
            project: self,
            from_dir: from_dir.into(),
            by_source: BTreeMap::new(),
        }
    }

    fn specifier(&self, symbol: &str, origin: &Origin, from_dir: &Path) -> Result<String> {
        match (origin, &self.core) {
            (Origin::Core, CoreSource::Package(package)) => Ok(package.clone()),
            (Origin::Core, CoreSource::Local) => match legacy_core_path(symbol) {
                Some(path) => Ok(relative_import(from_dir, path)),
                None => bail!(
                    "`{symbol}` is set to come from \"core\", but this project has no core \
                     package and ncli doesn't know where `{symbol}` lives locally. Set \
                     `imports.core` in {CONFIG_FILE} or give its path under src/."
                ),
            },
            (Origin::Src(path), _) => Ok(relative_import(from_dir, path)),
        }
    }
}

/// Does `package.json` list `package` in `dependencies` or `devDependencies`?
fn depends_on(root: &Path, package: &str) -> Result<bool> {
    let path = root.join("package.json");
    if !path.exists() {
        return Ok(false);
    }
    let text = fs::read_to_string(&path).context("Failed to read package.json")?;
    let json: serde_json::Value =
        serde_json::from_str(&text).context("Invalid package.json")?;
    Ok(["dependencies", "devDependencies"]
        .iter()
        .any(|key| json.get(key).and_then(|deps| deps.get(package)).is_some()))
}

/// Import path from a file in `from_dir` to `target`, both relative to `src/`.
/// `relative_import("item/controllers", "common/libraries/common.job")` is
/// `"../../common/libraries/common.job"`.
pub fn relative_import(from_dir: &Path, target: &str) -> String {
    let parts = |p: &Path| -> Vec<String> {
        p.components()
            .filter_map(|c| match c {
                Component::Normal(s) => Some(s.to_string_lossy().into_owned()),
                _ => None,
            })
            .collect()
    };
    let from = parts(from_dir);
    let to = parts(Path::new(target));
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();

    let ups = from.len() - common;
    let mut segments: Vec<String> = if ups == 0 {
        vec![".".into()]
    } else {
        vec!["..".into(); ups]
    };
    segments.extend(to[common..].iter().cloned());
    segments.join("/")
}

/// The project-dependent `import` lines of one generated file.
pub struct Imports<'p> {
    project: &'p Project,
    from_dir: PathBuf,
    by_source: BTreeMap<String, BTreeSet<String>>,
}

impl Imports<'_> {
    pub fn add(&mut self, symbol: &str, origin: &Origin) -> Result<&mut Self> {
        let source = self.project.specifier(symbol, origin, &self.from_dir)?;
        self.by_source
            .entry(source)
            .or_default()
            .insert(symbol.to_string());
        Ok(self)
    }

    pub fn core(&mut self, symbols: &[&str]) -> Result<&mut Self> {
        for symbol in symbols {
            self.add(symbol, &Origin::Core)?;
        }
        Ok(self)
    }

    /// One `import` per source, names sorted. Packages come before relative
    /// paths; within each group sources are sorted. Like prettier, an import
    /// of several names that overflows the print width gets one name per
    /// line; a single-name import always stays on one line.
    pub fn render(&self) -> String {
        let mut sources: Vec<_> = self.by_source.iter().collect();
        sources.sort_by_key(|(source, _)| (source.starts_with('.'), source.as_str()));

        sources
            .into_iter()
            .map(|(source, names)| {
                let names: Vec<&str> = names.iter().map(String::as_str).collect();
                let line = format!("import {{ {} }} from '{source}';", names.join(", "));
                if names.len() == 1 || line.len() <= PRINT_WIDTH {
                    line
                } else {
                    let body: String = names.iter().map(|n| format!("    {n},\n")).collect();
                    format!("import {{\n{body}}} from '{source}';")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Replace the `{{imports}}` line of `template` with the rendered block
    /// (or drop the line when there is nothing to import).
    pub fn fill(&self, template: &str) -> String {
        let block = self.render();
        if block.is_empty() {
            template.replace("{{imports}}\n", "")
        } else {
            template.replace("{{imports}}", &block)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn project(core: CoreSource) -> Project {
        Project {
            core,
            has_config: false,
            scopes: default_scopes(),
            module_imports: vec![],
            entity_base: EntityBase::default(),
        }
    }

    #[test]
    fn relative_import_walks_up_and_down() {
        let from = Path::new("item/controllers");
        assert_eq!(
            relative_import(from, "common/libraries/common.job"),
            "../../common/libraries/common.job"
        );
        assert_eq!(relative_import(Path::new("item"), "user/user.module"), "../user/user.module");
        assert_eq!(relative_import(from, "item/dtos/x.dto"), "../dtos/x.dto");
        assert_eq!(relative_import(Path::new("item"), "item/item.module"), "./item.module");
    }

    #[test]
    fn legacy_core_symbols_import_from_their_own_files() {
        let p = project(CoreSource::Local);
        let mut imports = p.imports("item/libraries");
        imports.core(&["ProcessCommonList", "OwnershipScope"]).unwrap();
        assert_eq!(
            imports.render(),
            "import { OwnershipScope } from '../../common/libraries/ownership.scope';\n\
             import { ProcessCommonList } from '../../common/libraries/process.common.list';"
        );
    }

    #[test]
    fn package_core_symbols_merge_into_one_sorted_import() {
        let p = project(CoreSource::Package(NEST_CORE_PACKAGE.into()));
        let mut imports = p.imports("item/libraries");
        imports.core(&["CommonSubscriber", "Auth"]).unwrap();
        assert_eq!(
            imports.render(),
            "import { Auth, CommonSubscriber } from '@lumivyatechnology/nest-core';"
        );
    }

    #[test]
    fn long_imports_wrap_like_prettier() {
        let p = project(CoreSource::Package(NEST_CORE_PACKAGE.into()));
        let mut imports = p.imports("item/libraries");
        imports
            .core(&["ProcessCommonList", "OwnershipScope", "ListConfigOptionsDto"])
            .unwrap();
        assert_eq!(
            imports.render(),
            "import {\n    ListConfigOptionsDto,\n    OwnershipScope,\n    ProcessCommonList,\n} \
             from '@lumivyatechnology/nest-core';"
        );
    }

    #[test]
    fn single_name_imports_never_wrap() {
        let p = project(CoreSource::Local);
        let mut imports = p.imports("item/libraries");
        imports.core(&["FindConfigOptionsDto"]).unwrap();
        let line = imports.render();
        assert!(line.len() > PRINT_WIDTH && !line.contains('\n'), "{line}");
    }

    #[test]
    fn packages_sort_before_relative_paths() {
        let p = project(CoreSource::Package(NEST_CORE_PACKAGE.into()));
        let mut imports = p.imports("item/controllers");
        imports
            .add("TenantAccessService", &Origin::Src("tenancy/tenant.access.service".into()))
            .unwrap();
        imports.core(&["Auth"]).unwrap();
        assert_eq!(
            imports.render(),
            "import { Auth } from '@lumivyatechnology/nest-core';\n\
             import { TenantAccessService } from '../../tenancy/tenant.access.service';"
        );
    }

    #[test]
    fn unknown_core_symbol_without_package_is_an_error() {
        let p = project(CoreSource::Local);
        let err = p.imports("x").add("Nope", &Origin::Core).err().unwrap();
        assert!(err.to_string().contains("`Nope`"), "{err}");
    }

    #[test]
    fn route_prefix_is_empty_or_ends_in_one_slash() {
        let mut scope = default_scopes().remove(0);
        for (route, expected) in [
            ("business/", "business/"),
            ("business", "business/"),
            ("business//", "business/"),
            ("", ""),
            ("/", ""),
            ("api/v1", "api/v1/"),
        ] {
            scope.route = route.into();
            assert_eq!(scope.route_prefix(), expected, "{route:?}");
        }
    }

    #[test]
    fn scope_expr_keeps_legacy_factories_only_for_legacy_without_config() {
        let legacy = project(CoreSource::Local);
        let package = project(CoreSource::Package(NEST_CORE_PACKAGE.into()));
        let [business, user] = [&legacy.scopes[0], &legacy.scopes[1]];

        assert_eq!(legacy.scope_expr(business), "OwnershipScope.forBusiness(business)");
        assert_eq!(legacy.scope_expr(user), "OwnershipScope.forOwner(owner)");
        assert_eq!(package.scope_expr(business), "OwnershipScope.for('business_id', business.id)");
        assert_eq!(package.scope_expr(user), "OwnershipScope.for('owner_id', owner.id)");

        let configured = Project { has_config: true, ..project(CoreSource::Local) };
        assert_eq!(configured.scope_expr(user), "OwnershipScope.for('owner_id', owner.id)");
    }
}
