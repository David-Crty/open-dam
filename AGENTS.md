# Laravel for Rust Application

This is a full-stack Laravel for Rust application with an Inertia + React + TypeScript + Tailwind frontend.

## Project Layout

- `src/app.rs` — Application configuration (`Application::configure()`), migrations, auth, routing, and middleware.
- `src/routes/` — Route definitions (`web.rs`, `api.rs`, `channels.rs`).
- `src/http/handlers/` — Request handlers organized by resource.
- `src/http/middleware/` — Application middleware (including `HandleInertiaRequests`).
- `src/models/` — Database models and factories.
- `src/config/` — Application configuration structs.
- `src/console/` — Console commands.
- `src/events/` & `src/listeners/` — Application events and listeners.
- `database/migrations/` — SQL migrations.
- `resources/js/pages/` — Inertia React page components.
- `tests/` — Feature and direct component tests (`#[laravel::test]`).

## Commands

- Run tests: `cargo test` (filter by name, e.g. `cargo test posts`)
- Run app commands: `laravel <command>` (e.g. `laravel route:list`, `laravel list`, `laravel migrate`), or `cargo run -- <command>` if the `laravel` CLI is not installed
- Lint Rust: `cargo clippy --all-targets`
- Format Rust: `cargo fmt`
- Typecheck frontend: `npm run types:check`
- Lint/format frontend: `npm run check` / `npm run check:fix`
- Build frontend assets: `npm run build` (server-side rendering is off: `inertia({ ssr: false })` in `vite.config.ts`)

## Conventions

- Check the installed framework docs first. Never guess Laravel for Rust APIs from Laravel PHP or other Rust frameworks—use the `writing-laravel-rust-apps` skill to locate and read the exact Markdown docs for the installed `laravel-rust` version.
- Check sibling files before adding new code and match the application's existing patterns. Be disciplined about creating new folders—organize cleanly by domain, keep a model's factory and policy in the same file as the model, and group small sets of events or listeners together rather than splitting every type into its own file.
- Keep handlers lean and resource-oriented, using standard CRUD actions (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`). When an operation doesn't fit those verbs, create a focused sub-resource handler module rather than adding custom verb functions to an existing resource.
- Write expressive, direct, idiomatic Rust. Favor clear domain names, short cohesive functions, and shallow structure over layers of indirection (no speculative repositories or abstract wrappers). Use comments sparingly—only for a non-obvious *why*, never to narrate what the code does.
- Keep tests straightforward and focused on app behavior. Write HTTP feature tests (`app.get`, `app.post`, etc.) with subsystem fakes (`queue::fake`, `mail::fake`, etc.), and test jobs, listeners, and scheduled logic directly in their own test files. Verify changes with real tests rather than throwaway scripts, and do not test framework behavior itself.

## Skills

Load the relevant skill under `.agents/skills/` when working on these areas:

- `writing-laravel-rust-apps` — Locating version-matched framework docs, application structure, resource handlers, action functions, and Rust style.
- `database-and-models` — Models, typed queries, relationships, forward-only migrations, schema builder, and factories.
- `validation-and-input` — Typed request bodies (`Valid<T>`), query structs (`Query<T>`), authorization hooks, and custom rules.
- `auth-and-authorization` — Session/request authentication, auth pages, `#[policy]` structs, and permission checks.
- `queues-and-workflows` — Queued jobs, durable workflows, events, listeners, and scheduled tasks.
- `testing-laravel-rust-apps` — Writing feature tests, database/factory/seeder setup, faking subsystems, and testing jobs and scheduled code directly.
- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.
- `upgrading-laravel-rust` — Upgrading `laravel-rust` to the latest release and applying applicable changes from the bundled `docs/upgrade.md`.

## Open DAM

- The SDKs live in `sdk/`, one folder per language, each with its own tests. `sdk/rust` (crate `open-dam-sdk`, a member of the Cargo workspace that `cargo test` and `cargo clippy` cover) holds everything about delivery URLs that needs no framework, I/O, or network: the transformation grammar (`transformation`), building, parsing, and signing `/media` paths (`OpenDam`, `MediaPath`), and the fetch sources (`fetch`). The app uses it rather than its own copy, and keeps the policy: when to sign and with which key, preset lookup, limits, and reading sources. Its errors get their status in `with_errors` (`src/app.rs`), since `Status` can't be derived on another crate's types. `sdk/js/url` (`@open-dam/url`, in the npm workspaces `sdk/js/*`) is the TypeScript side without signing: the step types, the canonical string, and unsigned asset URLs. Its `exports` point at the TypeScript source, so the app imports it like any package with no build step; run its tests with `npm test -w @open-dam/url`. `sdk/js/react` (`@open-dam/react`) is `OpenDamImage`: built from a public ID once `configureOpenDam` names the instance, or from a URL a server signed, with `srcset`, lazy loading, a color or blurred placeholder, a loader, and a fallback. The back-office uses it with server-signed URLs only (`AssetThumbnail`, the share links list, and the asset and share previews), so it never configures an instance. Both URL SDKs' tests read the cases in `sdk/spec/transformations.json`, so add one there when the grammar changes. With the workspaces, Vite+ needs `vp -C .` to build or serve the app at the root, which the npm scripts do.
- Domain logic lives in `src/support/` (`imaging.rs` runs the image-rs pipeline, `delivery.rs` builds an organization's `/media` URLs with `MediaUrls::of(id)`, memoized per request, and decides which need a signature, `sources.rs` reads fetch sources) and `src/actions/` (uploads, purging, rendering derivatives).
- `/media/{*path}` is registered outside the `web` group (`src/routes/media.rs`) so delivery responses carry no session cookie and can be cached by CDNs.
- Storage locations are rows in `storage_locations`, turned into disks with `storage::build` and cached per id, rebuilt when `updated_at` or the settings change (each test has its own database, so ids repeat across tests); there are no named disks for assets. Test factories point local locations at temp directories.
- Dynamic Image Transformation (off by default; the instance must allow it and the organization turn it on) fetches an image from one of the organization's storage locations (with its saved connection), any S3 bucket the server's AWS credentials can read, a public URL, or a file under the instance's `dynamic_local_root`, at `/media/s--sig--/fetch/{transformation/}{source}.{ext}`. `source` is a base64url `FetchRequest` (`open_dam_sdk::fetch`) naming the organization whose presets apply; fetch URLs are always signed, built by `dynamic_image_urls::store` (web and `POST /api/v1/dynamic-images`, `fetch-images` permission). Outputs are saved under the organization's `dynamic_images_path` in its default storage location, tracked by `DynamicRendition`, and purged daily when unused for its `dynamic_images_ttl_days`. URL sources connect only to the public address they were checked against (any address with the instance's `dynamic_allow_private_urls`, for development) and never follow redirects.
- Transformations have one model on each side. In Rust, forms take the string with the `ValidTransformation` rule (`src/rules.rs`) and handlers re-parse it with `?`; a parsed `Transformation` serializes as its canonical string and its `steps` as objects. In React, `@open-dam/url` mirrors those step objects and writes the canonical string (`lib/transformations.ts` keeps the editor's choices and labels), `TransformationEditor` edits a chain as a preset with adjustments after it, custom steps, or raw text (parsed by `POST /parsed-transformations`), and `useTransformationUrl` + `TransformationPreview` ask the server for signed URLs. The asset page, presets, and the Dynamic Image Transformation page all use them.
- Each organization signs its URLs with its own `signing_secret` (an `Encrypted` column, never serialized), which servers holding it can also sign with through the SDKs. `Organization::generate_signing_secret` makes one wherever an organization is created, including the default organization in its migration. Admins see it masked and regenerate it on `/settings/general` (`signing_secrets::store`), which breaks URLs signed with the old one.
- Settings live in the database, not the environment (which only describes the deployment). `InstanceSettings` (`src/models/settings.rs`, one `instance_settings` row, super admins, `/settings/instance`) sets server-wide limits and the dynamic image guards; `OrganizationSettings` (the `organizations.settings` JSON, `manage-settings` permission, `/settings/general`) sets each library's behaviour. Both are JSON structs whose `Default` holds the defaults, so a new setting needs no migration. Read them with `InstanceSettings::current()` and `OrganizationSettings::of(id)`/`current()`, memoized per request; `of` narrows the organization's values to the instance's limits. Tests change them with `crate::configure_instance` and `crate::configure_organization`.
- Everything in a library (storage locations, folders, assets, presets, share links, invitations, API keys) belongs to an organization. `set_current_organization` (web, from the session) or the `ApiKeys` guard (from the key) calls `Organization::enter`, and code reads `Organization::current_id()`. Route model binding isn't scoped, so handlers check records with `user.authorize(Permission::X, &record)`, which answers `404` for another organization's records; `#[validate(authorize(Permission::X))]` on forms checks only the permission.
- Roles and permissions use `spatie-laravel-permission` in teams mode (team = organization): `Role` is its `TeamRole`, roles are global and assigned per organization, one per member. The `Permission` enum in `src/models/role.rs` is the catalogue; its rows and the built-in `admin`/`editor`/`viewer` roles are seeded by migration, so a new permission needs a migration too. API key scopes narrow the role's permissions. Super admins (`users.is_super_admin`, `SuperAdminPolicy`) manage organizations and custom roles and have every permission everywhere.
- The sample library (`actions::sample_library`: folders, presets, and the CC0 images in `resources/sample-library`, compiled into the binary) is installed by the development seeder and, when the box is ticked, by `/setup` in production. Anything only safe in development, such as known logins or fetching private URLs, belongs in the seeder instead.
- Test factories put records in `Organization::DEFAULT_ID`; `User::factory().admin()`/`editor()`/`viewer()` join it with that role, `member_of(id, role)` joins another.
- Feature tests live in one binary, `tests/feature/main.rs`, with a module per resource, to keep link times short. They need the compose Postgres running.
- Frontend tests mirror the databasement project: Vitest + Testing Library in `tests/js`, with `renderPage` (mounts a page through Inertia's `App` and spies on `router.visit`) and `fakeHttp` (answers `lib/http.ts` requests). Pages are rendered from fixtures that Rust feature tests export with `crate::export_page_fixture(&response, "variant")`; when a page's props change, export a fixture from the test that renders it and keep the page's exported `Props` type in sync. Coverage thresholds in `vitest.config.ts` only ever go up.
- The design system lives at https://claude.ai/artifact/3LX1Gssiot128YwHNm1WBi (black/white + one orange, grain gradient, motion rules). In code, values live in `resources/css/app.css` (shadcn variables plus `primary-hover`, `brand` for orange text, `brand-subtle`, `destructive-subtle`, `success`, `warning`, the `shadow-popover|dialog|lift|glow` elevations, `ease-spring`, `text-title`) and the `grain`, `checkerboard` and `lift` utilities; variants live in `components/ui` (cva); repeated page structure lives in components (`PageHeader`, `EmptyState`, `BrandMark` (the fox mark), `Wordmark` (the gradient app name), `Code`/`CodeBlock`, `fileSummary` for asset meta lines). Reach for those before writing classes, and add an `@utility` only for a visual effect that isn't a component. Keep orange for the one primary action, selection and focus; `grain` only on auth, setup, error and share screens.
- The Docker image is distroless (no shell): `open-dam start` (`src/console/start.rs`) generates the key if needed, migrates, then runs or supervises the web server, queue worker, and scheduler according to the `ENABLE_*` variables (`Processes` in `src/config/processes.rs`). `.github/workflows/docker.yml` pushes `ghcr.io/david-crty/open-dam:latest` on `main`.
