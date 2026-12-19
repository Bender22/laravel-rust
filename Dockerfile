FROM node:24-bookworm-slim AS assets

WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build

FROM rust:1.100-bookworm AS builder

WORKDIR /app
RUN apt-get update \
    && apt-get install -y --no-install-recommends build-essential pkg-config libssl-dev ca-certificates \
    && rm -rf /var/lib/apt/lists/*
COPY Cargo.toml Cargo.lock build.rs ./
COPY .cargo ./.cargo
COPY src ./src
COPY database ./database
COPY resources ./resources
RUN cargo build --release --locked

FROM debian:bookworm-slim AS runtime

WORKDIR /app
ENV APP_ENV=production APP_DEBUG=false APP_BASE_PATH=/app
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libgcc-s1 libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app \
    && mkdir -p storage/app storage/framework/cache storage/framework/sessions storage/framework/views storage/logs \
    && chown -R app:app /app
COPY --from=builder --chown=app:app /app/target/release/laravel-rust /app/app
COPY --from=assets --chown=app:app /app/public /app/public
COPY --chown=app:app resources/views ./resources/views
USER app
EXPOSE 10000
CMD ["sh", "-c", "test -n \"${APP_KEY:-}\" || { echo 'APP_KEY is required. Set it in the Render service Environment settings.' >&2; exit 1; }; ./app migrate --force && exec ./app serve --host 0.0.0.0 --port ${PORT:-10000}"]
