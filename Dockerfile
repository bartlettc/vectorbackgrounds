FROM node:24-bookworm-slim AS frontend
WORKDIR /app

COPY package.json package-lock.json ./
RUN npm ci
COPY vite.config.ts tsconfig.json ./
COPY resources/ resources/
COPY public/ public/
RUN npm run build

FROM rust:1.100.1-bookworm AS backend
WORKDIR /app

COPY Cargo.toml Cargo.lock build.rs ./
COPY src/ src/
COPY database/ database/
ARG CARGO_BUILD_JOBS=1
RUN cargo build --release --locked

FROM debian:bookworm-slim
WORKDIR /app

RUN apt-get update \
    && apt-get install -y --no-install-recommends ca-certificates curl \
    && rm -rf /var/lib/apt/lists/* \
    && useradd --system --user-group vectorbackgrounds \
    && install -d -o vectorbackgrounds -g vectorbackgrounds storage/app storage/logs

COPY --from=backend /app/target/release/vectorbackgrounds ./
COPY --from=frontend /app/public/ public/
COPY resources/views/ resources/views/

ENV APP_ENV=production \
    APP_DEBUG=false \
    SERVER_HOST=0.0.0.0 \
    SERVER_PORT=8000 \
    LOG_CHANNEL=stderr

USER vectorbackgrounds
EXPOSE 8000
HEALTHCHECK --start-period=60s CMD curl --fail --silent --max-time 5 "http://127.0.0.1:${SERVER_PORT}/up" || exit 1
CMD ["sh", "-c", "./vectorbackgrounds migrate --force && exec ./vectorbackgrounds"]
