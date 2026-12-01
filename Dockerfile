# syntax=docker/dockerfile:1
# Verifica o projeto e gera o build da interface em um ambiente limpo.
#
#   docker build --output type=local,dest=dist-docker .
#
# O app para macOS (.app) NÃO é gerado aqui: o container é Linux, e o app precisa do SDK da
# Apple (IOBluetooth e as janelas nativas). Para ele, use ./build.sh em um Mac.

FROM node:26-slim AS frontend
WORKDIR /app
COPY package.json package-lock.json ./
RUN npm ci --no-audit --no-fund
COPY index.html tsconfig.json vite.config.ts ./
COPY src ./src
RUN npm test && npm run build

FROM rust:1-slim AS core
WORKDIR /app
COPY src-tauri/src ./src-tauri/src
COPY src-tauri/proto ./src-tauri/proto
COPY docker/core-tests ./docker/core-tests
RUN cargo test --locked --manifest-path docker/core-tests/Cargo.toml && touch /core-tests.ok

# o que sai com --output; a cópia de core-tests.ok obriga os testes do Rust a passarem
FROM scratch
COPY --from=frontend /app/dist /dist
COPY --from=core /core-tests.ok /core-tests.ok
