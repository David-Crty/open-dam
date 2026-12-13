@AGENTS.md

## Development phase

Open DAM isn't public yet, so:

- Commits go straight to `main`; no feature branches or pull requests.
- Don't commit or push after each change. Leave the work uncommitted while we iterate on a topic, so
  one feature becomes one commit rather than a trail of follow-up fixes. When we move on to something
  unrelated, or the uncommitted work has grown large, say that it's a good point to commit, and commit
  and push only once asked.
- Breaking changes are fine: URLs, JSON shapes, page props, config variables, and the database schema
  may change without compatibility shims. Edit an existing migration instead of adding one when that
  keeps the history simpler, and say that a fresh database (`make fresh`) is needed.

## Logging in locally

Use the seeded admin, `admin@example.com` / `password` (`database/seeders/mod.rs`). Seed a new
database with `cargo run -- migrate:fresh --seed` rather than creating users through `/setup`.

## Working in a worktree

The main checkout often has `make dev` running (server on :8000, Vite on 5173) and another session's
changes, so a worktree runs its own instance beside it. From the worktree root:

- `cp -r --reflink=always ../../../target ./target` reuses the compiled dependencies instantly on
  btrfs, and `ln -s ../../../node_modules node_modules` skips `npm install`. Through the link,
  `@open-dam/*` resolve to the main checkout's `sdk/js`, so to change the SDKs, copy `node_modules` like
  `target` instead (its workspace links are relative).
- Copy the main checkout's `.env`, then set `APP_URL=http://localhost:8010`, `SERVER_PORT=8010`
  (the server ignores `PORT`), a database of its own in `DATABASE_URL`, and
  `SESSION_COOKIE=open_dam_worktree_session`. Cookies are scoped to the host, not the port, so two
  instances on `localhost` with the same cookie name log each other out and requests answer `401`.
- The seed makes the compose S3 bucket the default storage, and renditions are stored by asset id, so
  give the worktree a bucket of its own: set `S3_BUCKET=open-dam-<name>` in its `.env` and create it
  with `S3_BUCKET=open-dam-<name> docker compose run --rm s3-bucket`.
- Create the database with `docker exec open-dam-postgres-1 createdb -U open_dam open_dam_<name>`,
  then seed it as above. It lives in the compose Postgres next to the main checkout's `open_dam`, so
  clean up with `dropdb`, never by removing the container or its volume.
- Run `./target/debug/open-dam` and `./target/debug/open-dam queue:work` after `cargo build`, and
  restart them after Rust changes (no nodemon). Run Vite with `npx vp -C . dev --port 5180 --strictPort`;
  it writes the worktree's `public/hot`, which the worktree's server reads.
- Both instances run `target/debug/open-dam`, so stop the worktree's by working directory
  (`readlink /proc/<pid>/cwd`), never by name.
- `cargo test` and `make fixtures` need nothing extra: each test creates its own database.
- Ship by rebasing onto the local `main`, which may hold another session's unpushed commits, then
  leaving the worktree and running `git merge --ff-only worktree-<name>` in the main checkout once
  its tree is clean. A session inside a worktree can't run git against the main checkout.
- Before removing the worktree, drop its database
  (`docker exec open-dam-postgres-1 dropdb -U open_dam open_dam_<name>`), remove its bucket
  (`docker compose run --rm --entrypoint aws s3-bucket --endpoint-url http://s3:9000 s3 rb s3://open-dam-<name> --force`),
  and `unlink node_modules` (unless it's a copy).
