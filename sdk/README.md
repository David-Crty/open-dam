# Open DAM SDKs

Packages that build Open DAM delivery URLs in other applications. Open DAM uses them itself, so they
can't drift from what the server accepts.

| Package | Folder | For |
| --- | --- | --- |
| [`open-dam-sdk`](rust/README.md) (crate) | `sdk/rust` | Rust servers: the transformation grammar, building, parsing, signing, and verifying `/media` URLs, and Dynamic Image Transformation sources. The server's own delivery code |
| [`@open-dam/url`](js/url/README.md) | `sdk/js/url` | TypeScript, in browsers and servers: transformation steps, their canonical string, and unsigned URLs, with no dependencies |
| [`@open-dam/react`](js/react/README.md) | `sdk/js/react` | `OpenDamImage`, a React image with a `srcset`, lazy loading, and placeholders, built on `@open-dam/url` |

Each package lives in `sdk/<language>/<package>`, the folder named after the package. `sdk/rust` stays
flat while it's the only crate.

`spec/transformations.json` holds the cases the crate's and `@open-dam/url`'s tests both read:
transformation strings with the steps they parse into, and URLs with their parts. Add a case there when
the grammar changes, so neither can change it without the other noticing.

## Signing

Private assets, Dynamic Image Transformation URLs, and ad-hoc transformations when the organization
requires signed ones need a signature: an HMAC of the path under the organization's signing secret,
shown and regenerated under **Settings → General**. Browser packages never sign, so the secret can't
end up in a front-end bundle; they take the URL a server signed instead. Servers sign with the secret,
through the Rust crate today, and in Node through a future `@open-dam/node`.

## In Open DAM

The app consumes the packages from source. The crate is a member of the Cargo workspace (the root
`Cargo.toml`), and `sdk/js/*` are npm workspaces whose `exports` point at their TypeScript sources, so
the app imports them like any package. Nothing is built until they're published.

## Tests

Each package tests itself, from the repository root:

```sh
cargo test -p open-dam-sdk          # also run by cargo test, and linted by cargo clippy
npm test -w @open-dam/url
npm test -w @open-dam/react
npm run types:check --workspaces    # both npm packages, tests included
```

The app's `npm test` doesn't run the npm packages' tests. In CI, `.github/workflows/sdk.yml` runs these
checks, one job per language, when `sdk/` or a lockfile changes; a new language adds its job there.
