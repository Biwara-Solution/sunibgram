# syntax=docker/dockerfile:1
# One image: the server, with the website that it serves.

FROM node:24-slim AS website
WORKDIR /frontend
COPY frontend/package.json frontend/package-lock.json ./
RUN npm ci
COPY frontend/ ./
# For the GIFs in posts. The website has no other setting.
ARG PUBLIC_KLIPY_API_KEY=
ENV PUBLIC_KLIPY_API_KEY=$PUBLIC_KLIPY_API_KEY
RUN npm run build

FROM rust:1-slim-trixie AS server
WORKDIR /backend
# The version of Rust is in this file, the same one as on your computer.
COPY backend/rust-toolchain.toml ./
RUN rustup show active-toolchain || rustup toolchain install
COPY backend/ ./
# The queries were checked against the database before the commit: .sqlx has the result.
ENV SQLX_OFFLINE=true
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/backend/target \
    cargo build --release --locked && cp target/release/sunibgram /usr/local/bin/

FROM debian:trixie-slim
RUN apt-get update && apt-get install -y --no-install-recommends ca-certificates && rm -rf /var/lib/apt/lists/*
COPY --from=server /usr/local/bin/sunibgram /usr/local/bin/
COPY --from=website /frontend/build /website
ENV WEB_DIR=/website
USER nobody
EXPOSE 8080
CMD ["sunibgram"]
