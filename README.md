# ncli

A Rust-powered CLI utility for managing and generating resources inside
a NestJS project.

`ncli` helps you keep your NestJS project structure consistent by
syncing and generating common backend components such as entities,
controllers, DTOs, services, modules, and more.

---

## ✨ Features

- Sync NestJS project resources
- Generate common NestJS building blocks
- Works with legacy projects (local `src/common`, `src/user`) and projects
  built on `@lumivyatechnology/nest-core`
- Configurable ownership scopes (business, user, tenant, ...) via `.ncli.json`
- Configurable entity base class (`entityBase`) via `.ncli.json`
- Controller routes that include the resource path (`business/transactions`)
- Accepts resource names in any case (`artwork`, `art-work`, `ArtWork`)
- Missing or foreign records return 404, not 401 (so clients don't treat
  them as an expired session)
- Ensures execution only inside a valid NestJS project
- Automatically runs formatting and linting after operations
- Fast and portable (compiled Rust binary)

---

## 📦 Installation

### Install from crates.io

```bash
cargo install ncli
```

### Install from a local checkout

```bash
cargo install --path .
```

This replaces the binary at `~/.cargo/bin/ncli`.

### Verify installation

```bash
ncli --help
```

---

## ⚠️ Requirements

You must run `ncli` inside the root of a valid NestJS project.

A directory is considered valid if it contains:

- `nest-cli.json`
- `src/main.ts`
- `package.json`

If not, you will see:

    ✖ Not a NestJS project root.
    Make sure you run this from your NestJS project directory.

---

## 🚀 Usage

### Sync resources

```bash
ncli sync
```

Sync a specific resource:

```bash
ncli sync entities
ncli sync jobs
ncli sync components
ncli sync column-mappings
```

Default target: `all`

---

### Generate resources

```bash
ncli generate
```

Generate a specific resource:

```bash
ncli generate controller
ncli generate dto
ncli generate entity
ncli generate job
ncli generate listing
ncli generate module
ncli generate processor
ncli generate service
ncli generate subscriber
```

Default target: `all`

`generate` doesn't write `<module>.module.components.ts`; run `ncli sync`
afterwards so a newly generated module compiles.

Resource names (entity, controller, service, DTO, listing, processor, job,
subscriber) can be typed in any of these forms. They all generate the same
code:

| You type                                        | Classes                          | Variables | Files                  |
| ----------------------------------------------- | -------------------------------- | --------- | ---------------------- |
| `artwork`, `Artwork`                            | `ArtworkEntity`, `AddArtworkDto` | `artwork` | `artwork.entity.ts`    |
| `art-work`, `art_work`, `artWork`, `ArtWork`    | `ArtWorkEntity`, `AddArtWorkDto` | `artWork` | `art.work.entity.ts`   |

Names that are already PascalCase are used as-is. Module names are used
exactly as typed.

---

## 🧩 Project setup: legacy vs nest-core

`ncli generate` imports shared "core" code (`CommonEntity`, `CommonJob`,
`OwnershipScope`, `ProcessCommonList`, `OwnerAccessService`, ...) from one of
two places. It picks the source in this order:

1. `imports.core` in `.ncli.json`, if set.
2. `@lumivyatechnology/nest-core`, if `package.json` lists it in
   `dependencies` or `devDependencies`.
3. Otherwise the project's own files (legacy layout), e.g.
   `../../common/libraries/common.entity`.

In **package mode** (1 or 2):

- All core symbols come from one import, with names sorted:
  `import { CommonJob, QueueService } from '@lumivyatechnology/nest-core';`
- Ownership is built with `OwnershipScope.for('<column>', <owner>.id)`. This
  needs **nest-core 0.1.1 or later**; 0.1.0 doesn't export `OwnershipScope`.
- Generated modules import only `TypeOrmModule.forFeature(entities)` plus
  any `module.imports` from `.ncli.json`. `CoreModule.forRoot()` is global,
  so `CommonModule`/`UserModule` aren't needed.

In **legacy mode**, without a `.ncli.json`, generated code is exactly what
earlier ncli versions produced: per-file imports from `src/common`,
`src/user` and `src/business`, `OwnershipScope.forBusiness(...)` and
`OwnershipScope.forOwner(...)`, and modules that import `CommonModule`,
`BusinessModule` and `UserModule`. The one exception is the controller route,
which now includes the resource path (see [Controller routes](#controller-routes)).

`ncli sync` behaves the same in both modes.

---

## ⚙️ Configuration: `.ncli.json`

Optional. Put it in the project root, next to `package.json`.

```json
{
  "imports": { "core": "@lumivyatechnology/nest-core" },
  "scopes": [
    {
      "name": "tenant",
      "route": "tenant/",
      "column": "tenant_id",
      "accessService": {
        "class": "TenantAccessService",
        "path": "tenancy/services/tenant.access.service",
        "method": "validateAccess"
      }
    },
    {
      "name": "user",
      "route": "user/",
      "column": "owner_id",
      "accessService": { "class": "OwnerAccessService", "path": "core" }
    }
  ],
  "module": {
    "imports": [{ "name": "TenancyModule", "path": "tenancy/tenancy.module" }]
  }
}
```

Every key is optional. Unknown keys are rejected, so a typo fails loudly
instead of being ignored.

### `imports`

| Key    | Meaning                                                                                          |
| ------ | ------------------------------------------------------------------------------------------------ |
| `core` | Package to import core symbols from. Overrides the `package.json` check. Must not be empty. |

### `scopes`

The ownership scopes that `generate controller` and `generate service` create
files for. Without this key, ncli uses the built-in `business` and `user`
scopes. If the key is present it must list at least one scope.

| Key                    | Required | Default          | Meaning                                                                                          |
| ---------------------- | -------- | ---------------- | ------------------------------------------------------------------------------------------------ |
| `name`                 | yes      |                  | Drives names. `tenant` gives `tenant.item.controller.ts`, `TenantItemController`, `TenantItemService`. |
| `column`               | yes      |                  | Column holding the owner id, e.g. `tenant_id`. Used in `OwnershipScope.for()` and the service check.   |
| `accessService.class`  | yes      |                  | Injected service that returns the owner, e.g. `TenantAccessService`.                             |
| `accessService.path`   | yes      |                  | File under `src/`, without `.ts` (e.g. `tenancy/services/tenant.access.service`), or `"core"`.   |
| `accessService.method` | no       | `validateAccess` | Method called on the access service.                                                             |
| `route`                | no       | `<name>/`        | Controller route prefix, e.g. `tenant/`, or `""` for none. The resource path is appended to it.  |
| `variable`             | no       | camelCased name  | Local variable holding the owner. Set `"owner"` on a `user` scope to keep the old `owner` naming. |

`"path": "core"` means "import this class from the core source": the package
in package mode. In legacy mode it means ncli's known local file for that
class, which only exists for the classes the stubs use (e.g.
`OwnerAccessService`) and `CommonModule`/`UserModule`.

The interactive prompt lists the scopes in order, plus an "all" option
(labelled "Both" when there are two). With a single scope there is no
prompt.

For example, a `tenant` scope generates:

```ts
@Controller('tenant/items')
export class TenantItemController {
    constructor(
        private readonly tenantItemService: TenantItemService,
        private readonly tenantAccessService: TenantAccessService,
    ) {}

    @Post('search')
    async search(@Body() body: ItemListFilterDto) {
        const tenant = await this.tenantAccessService.validateAccess();

        return new ProcessItemList(
            OwnershipScope.for('tenant_id', tenant.id),
        ).process(body);
    }
    // ...
}
```

### Controller routes

A generated controller's route is the scope's `route` followed by the
resource path: `@Controller('<route><resource path>')`.

The resource path defaults to the kebab-case plural of the controller name:

| Controller name       | Resource path            | `business/` scope                 | `""` scope               |
| --------------------- | ------------------------ | --------------------------------- | ------------------------ |
| `Transaction`         | `transactions`           | `business/transactions`           | `transactions`           |
| `TransactionCategory` | `transaction-categories` | `business/transaction-categories` | `transaction-categories` |
| `VendorAccount`       | `vendor-accounts`        | `business/vendor-accounts`        | `vendor-accounts`        |
| `Party`               | `parties`                | `business/parties`                | `parties`                |

Pluralization uses simple English rules: a consonant + `y` becomes `ies`, a
word ending in `s`, `x`, `z`, `ch` or `sh` gets `es`, and anything else gets
`s`. Irregular plurals (`person` -> `persons`) need an override.

To override it, answer the prompt, which shows the default (press Enter to
accept it):

```
Route path [transaction-categories]: categories
```

`generate all` asks this last, after the listing and processor questions.

A `route` without a trailing slash still gets one (`business` + `transactions`
gives `business/transactions`), and an empty `route` gives just the resource
path. The result never contains `//`.

> **Changed in 0.1.8:** earlier versions emitted only the scope prefix
> (`@Controller('business/')`), so every controller in a scope shared the
> same paths (`POST /business/search`, ...) and had to be fixed by hand. This
> applies to legacy projects too: their controllers now get
> `business/<resources>` and `user/<resources>`. Nothing else in legacy output
> changed.

### `module.imports`

Modules that every newly generated `<module>.module.ts` imports. Each entry
has a `name` and a `path` (under `src/` or `"core"`). In legacy mode they are
added after `CommonModule`, `BusinessModule` and `UserModule`.

### `entityBase`

The class that `generate entity` extends. Without this key it is
`CommonEntity` from the core source, as before.

```json
"entityBase": { "class": "BusinessScopedEntity", "path": "business/libraries/business.scoped" }
```

| Key     | Required | Meaning                                                                                           |
| ------- | -------- | ------------------------------------------------------------------------------------------------- |
| `class` | yes      | Base class name, e.g. `BusinessScopedEntity`.                                                     |
| `path`  | yes      | File under `src/`, without `.ts`, or `"core"` to import it from the core source.                 |

With the config above, `generate entity` writes:

```ts
import { Entity } from 'typeorm';
import { BusinessScopedEntity } from '../../business/libraries/business.scoped';

@Entity('artworks')
export class ArtworkEntity extends BusinessScopedEntity {}
```

With `"path": "core"` the class joins the single
`@lumivyatechnology/nest-core` import. In legacy mode `"core"` only works for
`CommonEntity`, since ncli doesn't know where other classes live locally.

The base class file must **not** end in `.entity.ts`. `ncli sync` and
TypeORM's entity glob (`**/*.entity.ts`) would treat it as an entity of its
own. Name it something like `business.scoped.ts` instead. ncli rejects an
`entityBase.path` that ends in `.entity`.

### Legacy projects with a config file

Any `.ncli.json`, even one that only sets `imports`, makes generated code use
`OwnershipScope.for(...)`. A legacy project's local `OwnershipScope` must
then provide a static `for(column, id)`.

### Errors

ncli exits with code 1 and writes no files if `.ncli.json` (or
`package.json`) is invalid. For example:

```
Error: Invalid .ncli.json

Caused by:
    scope `tenant` is missing `column`
```

### After generating

The entity scaffold is an empty `class XEntity extends CommonEntity {}` (or
your `entityBase` class).
Generated services use `record.is_active` and the scope column (e.g.
`record.owner_id`), so add those columns to the entity before running `tsc`.

---

## 🛠 Command Reference

### `sync`

Sync existing NestJS project resources to maintain structural
consistency.

**Targets:**

- `entities`
- `jobs`
- `components`
- `column-mappings`
- `all` (default)

---

### `generate`

Generate new NestJS building blocks.

**Targets:**

- `controller`
- `dto`
- `entity`
- `job`
- `listing`
- `module`
- `processor`
- `service`
- `subscriber`
- `all` (default)

---

## 🔄 Post-Execution Hooks

After every successful command, `ncli` automatically:

1.  Runs the project formatter
2.  Runs the project linter

---

## 🧪 Development

```bash
cargo build
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

The tests run the real binary in temporary NestJS projects. They compare
every generated file byte for byte with the trees under `tests/golden/`:

- `legacy/`: no nest-core, no config. This must not change, except for
  intentional fixes such as the controller route in 0.1.8.
- `package/`: nest-core in `package.json`, no config.
- `package_tenant/`: nest-core with the tenant + user config in
  `tests/fixtures/config/tenant.ncli.json`.
- `routes/`: controllers only, for multi-word names and an empty scope
  route.
- `entity_base/`: entities only, with an `entityBase` from a project path and
  from `"core"`.
- `sync/`: `ncli sync` on `tests/fixtures/sync`.

After an intentional change to generated output, regenerate the golden
files and review the diff:

```bash
UPDATE_GOLDEN=1 cargo test
git diff tests/golden
```

---

## 🧱 Built With

- Rust
- clap
- anyhow
- colored

---

## 📄 License

MIT
