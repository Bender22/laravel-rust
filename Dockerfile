FROM node:24-bookworm-slim AS assets

WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci
COPY . .
RUN npm run build:ssr

FROM node:24-bookworm-slim AS node-deps

WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --omit=dev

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

FROM node:24-bookworm-slim AS runtime

WORKDIR /app
ENV APP_ENV=production APP_DEBUG=false APP_BASE_PATH=/app INERTIA_SSR=true
RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates libgcc-s1 libssl3 \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --uid 10001 --create-home app \
    && mkdir -p storage/app storage/framework/cache storage/framework/sessions storage/framework/views storage/logs \
    && chown -R app:app /app
COPY --from=builder --chown=app:app /app/target/release/laravel-rust /app/app
COPY --from=node-deps --chown=app:app /app/node_modules /app/node_modules
COPY --from=assets --chown=app:app /app/public /app/public
COPY --from=assets --chown=app:app /app/bootstrap/ssr /app/bootstrap/ssr
COPY --chown=app:app package.json ./package.json
COPY --chown=app:app resources/views ./resources/views
COPY --chown=app:app docker-entrypoint.sh ./docker-entrypoint.sh
USER app
EXPOSE 10000
CMD ["sh", "./docker-entrypoint.sh"]
