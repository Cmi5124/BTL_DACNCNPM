FROM rust:1.100.0-slim-trixie@sha256:24516ae4487ab804e3db145c93f7240e58e225587ab9b7c62ea31a218727bf67 AS build
WORKDIR /workspace
COPY services/backend/Cargo.toml services/backend/Cargo.lock services/backend/
COPY services/backend/build.rs services/backend/build.rs
COPY services/backend/src services/backend/src
COPY services/backend/migrations services/backend/migrations
COPY datasets datasets
COPY knowledge knowledge
COPY docs/requirements/MASTER_V020.md docs/requirements/MASTER_V020.md
COPY docs/requirements/MASTER_V030.md docs/requirements/MASTER_V030.md
COPY docs/requirements/INTERNAL_AI_POLICY_2026-12-05.md docs/requirements/INTERNAL_AI_POLICY_2026-12-05.md
COPY docs/architecture/openapi.json docs/architecture/openapi.json
RUN --mount=type=cache,target=/usr/local/cargo/registry --mount=type=cache,target=/workspace/services/backend/target cargo build --locked --release --jobs 2 --manifest-path services/backend/Cargo.toml && cp services/backend/target/release/ai-ims-backend /workspace/ai-ims-backend

FROM debian:trixie-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0
RUN groupadd --gid 10001 aiims && useradd --uid 10001 --gid aiims --no-create-home aiims
WORKDIR /app
COPY --from=build /workspace/ai-ims-backend /app/ai-ims-backend
USER aiims
ENV BIND_ADDRESS=0.0.0.0:8080
EXPOSE 8080
ENTRYPOINT ["/app/ai-ims-backend"]
