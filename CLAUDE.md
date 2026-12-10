@AGENTS.md

## Development phase

Open DAM isn't public yet, so:

- Commit and push straight to `main`; no feature branches or pull requests.
- Breaking changes are fine: URLs, JSON shapes, page props, config variables, and the database schema
  may change without compatibility shims. Edit an existing migration instead of adding one when that
  keeps the history simpler, and say that a fresh database (`make fresh`) is needed.
