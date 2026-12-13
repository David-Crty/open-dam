FROM rust:1.100-trixie AS backend-build

WORKDIR /app
COPY Cargo.toml Cargo.lock build.rs rustfmt.toml ./
COPY .cargo .cargo
COPY sdk/rust sdk/rust
COPY src src
COPY database database
COPY resources/sample-library resources/sample-library

# Cache mounts keep the registry and compiled dependencies between local builds.
RUN --mount=type=cache,target=/usr/local/cargo/registry \
    --mount=type=cache,target=/app/target \
    cargo build --release --locked \
    && cp target/release/open-dam /usr/local/bin/open-dam


FROM node:24-trixie-slim AS frontend-build

WORKDIR /app
COPY package.json package-lock.json ./
COPY sdk/js sdk/js
RUN npm ci

COPY vite.config.ts tsconfig.json ./
COPY resources resources
RUN npm run build


# Distroless: glibc and CA certificates, no shell or package manager, and a non-root user.
FROM gcr.io/distroless/cc-debian13:nonroot

ENV APP_ENV="production" \
    APP_DEBUG="false" \
    APP_BASE_PATH="/app" \
    APP_URL="http://localhost:8000" \
    LOG_CHANNEL="stderr" \
    CACHE_STORE="database" \
    SERVER_HOST="0.0.0.0" \
    SERVER_PORT="8000" \
    ENABLE_WEB_SERVER="true" \
    ENABLE_QUEUE_WORKER="true" \
    ENABLE_SCHEDULER="true" \
    ENABLE_DATABASE_MIGRATION="true"

WORKDIR /app

COPY --from=backend-build /usr/local/bin/open-dam /usr/local/bin/open-dam
COPY public /app/public
COPY --from=frontend-build /app/public/build /app/public/build
COPY resources/views /app/resources/views
COPY --chown=nonroot:nonroot storage /app/storage

EXPOSE 8000
VOLUME ["/app/storage/app"]

# `start` runs what the ENABLE_* variables turn on; any other command runs instead, like `key:generate`.
ENTRYPOINT ["open-dam"]
CMD ["start"]
