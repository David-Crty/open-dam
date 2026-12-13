# Open DAM

An open-source digital asset management tool: upload images and files, organize them in folders,
transform images on the fly through their URL, and share them with people outside your team.
Built with [Laravel for Rust](https://laravel.com/rust/docs), Inertia, React, and shadcn/ui.

## Quick start

Save this as `compose.yaml`:

```yaml
services:
    open-dam:
        image: ghcr.io/david-crty/open-dam:latest
        ports:
            - '8000:8000'
        environment:
            DATABASE_URL: postgres://open_dam:open_dam@postgres/open_dam
        volumes:
            - open-dam-storage:/app/storage/app
        depends_on:
            postgres:
                condition: service_healthy
        restart: unless-stopped

    postgres:
        image: postgres:18-alpine
        environment:
            POSTGRES_USER: open_dam
            POSTGRES_PASSWORD: open_dam
            POSTGRES_DB: open_dam
        volumes:
            - postgres:/var/lib/postgresql
        healthcheck:
            test: ['CMD', 'pg_isready', '-U', 'open_dam']
            interval: 5s
            retries: 10
        restart: unless-stopped

volumes:
    open-dam-storage:
    postgres:
```

Then start it, open <http://localhost:8000>, and create your administrator account:

```sh
docker compose up -d
```

The container migrates the database and runs the web server, queue worker, and scheduler. It
generates its application key on first start and keeps it in the `open-dam-storage` volume, with
uploaded files. To serve it from another address, set `APP_URL` (for example
`https://dam.example.com`). See [Docker](#docker) for the other settings.

## Features

- **Library** — drag-and-drop uploads of any file type, nested folders, tags, titles, alt text,
  search, batch move and trash, and a trash bin that purges itself after 30 days.
- **Image analysis** — dimensions, average color, and EXIF data (camera, lens, exposure, GPS) are
  read after each upload. Identical files are stored once.
- **On-the-fly transformations** — Cloudinary-style URLs, rendered once and cached on storage.
- **Presets** — named transformations such as `t_thumbnail`, editable from the UI.
- **Delivery control** — folders are public or private. Private assets are served only through
  signed, expiring URLs. Ad-hoc transformations can be required to be signed too.
- **Sharing** — public links to an asset or a folder, with an optional password, expiry date, and
  download permission.
- **Storage** — local disk and any S3-compatible service (AWS S3, Cloudflare R2, MinIO, RustFS),
  managed per organization with encrypted credentials.
- **Organizations** — separate libraries, each with its own members, storage, presets, and share
  links. Super admins create them and can switch into any of them; everyone else switches between
  the ones they belong to.
- **Roles** — built-in admin, editor, and viewer roles, plus custom roles made from a fixed set of
  permissions. Each member has one role per organization. Invitations go by email with a copyable link.
- **REST API** — personal API keys for uploading, listing, updating, and trashing assets, each bound
  to one organization and optionally limited to some permissions.

## Transformation URLs

```
/media/{transformation}/{public_id}.{format}
/media/c_fill,w_400,h_300,g_north/summer-hero-x7k2p9q1.webp
/media/t_thumbnail/summer-hero-x7k2p9q1.jpg
/media/w_800/e_grayscale/summer-hero-x7k2p9q1.avif
```

Components separated by `/` are applied in order. The URL's extension picks the output format. The
[SDKs](sdk/README.md) build these URLs in Rust, TypeScript, and React.

| Parameter | Meaning |
| --- | --- |
| `w_400`, `h_300` | Width and height in pixels |
| `c_scale`, `c_fit`, `c_limit`, `c_fill`, `c_pad`, `c_crop` | Resize mode (`limit` never enlarges) |
| `g_center`, `g_north`, `g_south_east`, … | Which part to keep when cropping |
| `ar_16:9` | Aspect ratio, with one or no dimension |
| `x_10`, `y_20` | Offset for `c_crop` |
| `dpr_2` | Device pixel ratio, from 0.5 to 4 |
| `a_90`, `a_180`, `a_270`, `a_hflip`, `a_vflip` | Rotate or flip |
| `e_grayscale`, `e_negate`, `e_blur:200`, `e_sharpen:100`, `e_brightness:20`, `e_contrast:20` | Effects |
| `b_rgb:ff0000` | Background for `c_pad` |
| `q_80`, `q_auto` | Quality for JPEG and AVIF |
| `f_jpg`, `f_png`, `f_webp`, `f_avif`, `f_gif`, `f_auto` | Output format |
| `t_name` | A named preset |

`f_auto` serves JPEG for opaque images, and WebP (or PNG) for transparent ones. Image processing uses
pure-Rust codecs ([image-rs](https://github.com/image-rs/image)), so WebP output is lossless and AVIF
is never picked automatically, because encoding it is slow. Supported inputs: JPEG, PNG, GIF (first
frame), WebP, BMP, and TIFF. Other files are stored and delivered as-is.

## Running locally

Requirements: Rust (see `rust-version` in `Cargo.toml`), Node 22+, and Docker.

```sh
make setup                    # .env and key, services, npm install, migrations
make dev                      # server, queue worker, and Vite
```

The `Makefile` also has `up`, `down`, `test`, `test-js`, `lint`, `fmt`, and `fresh` (reset the
database with demo data). Without make, the same steps are:

```sh
cp .env.example .env
cargo run -- key:generate
docker compose up -d          # Postgres and an S3-compatible server (RustFS)
npm install
cargo run -- migrate
npm run dev                   # server, queue worker, and Vite
```

Open <http://localhost:8000>. The first visit asks you to create the administrator account, a
super admin who also administers the default organization.
If you lose its password, set a new one with `cargo run -- user:password <email>`.

`compose.yaml` publishes Postgres on `FORWARD_DB_PORT` and RustFS on `FORWARD_S3_PORT` (5432 and
9000 by default), so you can move them if those ports are taken. To try S3 storage, add a location
in **Settings → Storage** with bucket `open-dam`, endpoint `http://127.0.0.1:9000`, path-style URLs,
and the `S3_ACCESS_KEY` / `S3_SECRET_KEY` from `.env`.

## Docker

Each push to `main` publishes `ghcr.io/david-crty/open-dam:latest` (amd64). One container runs
everything: it migrates the database, then starts the web server (port 8000), the queue worker,
and the scheduler. Choose what each container runs with these variables:

| Variable | Default | Runs |
| --- | --- | --- |
| `ENABLE_WEB_SERVER` | `true` | The web server |
| `ENABLE_QUEUE_WORKER` | `true` | The queue worker (image analysis, thumbnails, emails) |
| `ENABLE_SCHEDULER` | `true` | The scheduler (daily trash and dynamic image purges) |
| `ENABLE_DATABASE_MIGRATION` | `true` | Migrations before starting, waiting up to a minute for the database |

To scale them separately, run the same image several times: for example web containers with
`ENABLE_QUEUE_WORKER=false ENABLE_SCHEDULER=false`, and one worker with
`ENABLE_WEB_SERVER=false ENABLE_DATABASE_MIGRATION=false`. If any process stops, the container
exits, so keep a restart policy.

In production, set `APP_URL` to the public address and `APP_KEY` yourself (generate one with
`docker run --rm ghcr.io/david-crty/open-dam:latest key:generate --show`) rather than
relying on the generated key file. Store assets on S3, or keep the `/app/storage/app` volume.

## Configuration

Environment variables only describe the deployment (`APP_URL`, `APP_KEY`, `DATABASE_URL`, the mailer,
the `ENABLE_*` processes). Everything else is set in the app and saved in the database.

**Settings → Instance** (super admins) applies to the whole server:

| Setting | Default | Meaning |
| --- | --- | --- |
| Largest output | `5000` px | Largest width or height a transformation may produce |
| Largest file | `100` MB | The most any organization may allow for uploads and fetched images |
| Allow dynamic images | off | Let organizations turn on Dynamic Image Transformation: signed `/media/s--…--/fetch/…` URLs that transform images from any S3 bucket the server can read, a public URL, or the local source directory |
| Local source directory | `storage/app/sources` | The only server directory local sources are read from. Every organization can read it |
| Allow private URLs | off | Let URL sources reach localhost and private networks. Development only: in production it exposes internal services |

**Settings → General** (members with `manage-settings`, admins by default) applies to one organization:

| Setting | Default | Meaning |
| --- | --- | --- |
| Default visibility | public | Visibility of new top-level folders and of assets at the root |
| Require signed transformations | off | Ad-hoc transformations need signed URLs (presets always work) |
| Largest upload | `100` MB | Largest upload accepted, within the instance's largest file |
| Keep trash for | `30` days | Days before trashed assets are purged (`dam:purge-trash`, daily) |
| Serve dynamic images | off | Turn on Dynamic Image Transformation, once the instance allows it |
| Dynamic images folder | `dynamic` | Folder of the default storage location where their results are saved |
| Keep unused results for | `30` days | Days a result may go unrequested before it's deleted (`dam:purge-dynamic-images`, daily) |

Each organization also has a **signing secret**, generated with it and shown masked under
**Settings → General**. Signed URLs carry an HMAC under it, so a server that holds it can sign its own
URLs with an [SDK](sdk/README.md). Regenerating it breaks every URL signed with the old one.

Invitation emails go through the configured mailer (`MAIL_MAILER`, `log` by default). The invitation
link is always shown to the admin as well, so email is optional.

## API

Create a key in **Settings → API keys**. A key works in the organization it was created in, and can do
what its owner's role there allows, or less when it is given scopes.

```sh
curl -H "Authorization: Bearer $KEY" -F file=@photo.jpg -F folder_id=3 -F "tags[]=campaign" \
  http://localhost:8000/api/v1/assets
curl -H "Authorization: Bearer $KEY" "http://localhost:8000/api/v1/assets?tag=campaign&per_page=50"
curl -H "Authorization: Bearer $KEY" -X PATCH -H 'Content-Type: application/json' \
  -d '{"title":"Hero","tags":["home"]}' http://localhost:8000/api/v1/assets/12
curl -H "Authorization: Bearer $KEY" -X DELETE http://localhost:8000/api/v1/assets/12
curl -H "Authorization: Bearer $KEY" http://localhost:8000/api/v1/folders
```

Once dynamic images are on, a key with the `fetch-images` permission signs Dynamic Image
Transformation URLs. The source is `storage` (`location_id` of one of the organization's storage locations, and `path`),
`s3` (`bucket`, `key`, optional `region` and `endpoint`), `url`, or `local` (`path` under the
local source directory):

```sh
curl -H "Authorization: Bearer $KEY" -H 'Content-Type: application/json' \
  -d '{"source":"s3","bucket":"photos","key":"summer/beach.jpg","transformation":"c_fill,w_600,h_400/f_webp"}' \
  http://localhost:8000/api/v1/dynamic-images
```

## Development

```sh
make test                     # Rust unit and feature tests, against the compose Postgres
make test-js                  # export page fixtures, then the React tests with coverage
make lint                     # clippy and the frontend linter
make fmt
```

The React tests (Vitest and Testing Library, in `tests/js`) render each page with the props the
server really sends: the Rust feature tests write them to `tests/js/fixtures` when
`EXPORT_PAGE_FIXTURES=1` (`make fixtures`). The fixtures are typed with each page's `Props`, so
`npm run types:check` fails when the backend and a page disagree. Fixtures are generated, not
committed.

## License

Open DAM is open-source software licensed under the [MIT license](LICENSE.md).
