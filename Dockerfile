# Agora headless server in a container (draft, 2026-12-02 — not built yet: Docker Desktop was
# not running on the development machine). See docs/tech/19-docker-and-security.md.
#
#   docker compose up -d --build
#   docker compose run --rm agora claude auth login     # once: subscription login, no API key
#   docker compose run --rm agora codex login            # once
#   open http://127.0.0.1:4717/#admin=<AGORA_ADMIN_TOKEN>

# ---------------------------------------------------------------- build
FROM rust:1.85-bookworm AS build
WORKDIR /src
COPY . .
# Only the headless server and the MCP bridge; the Tauri desktop shell is Windows-only.
RUN cargo build --release -p agora-server --bin agora-server --bin agora-mcp

# ---------------------------------------------------------------- runtime
FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates curl git nodejs npm tini \
 && npm install -g @anthropic-ai/claude-code @openai/codex \
 && npm cache clean --force \
 && rm -rf /var/lib/apt/lists/*

# Repos mounted from the host belong to another uid; git refuses them without this.
RUN git config --system --add safe.directory '/workspace/*'  && git config --system --add safe.directory '/data/*'
# Never root: the agents run shell commands in /workspace.
RUN useradd --create-home --uid 10001 agora \
 && mkdir -p /data /workspace \
 && chown agora:agora /data /workspace
COPY --from=build /src/target/release/agora-server /usr/local/bin/agora-server
COPY --from=build /src/target/release/agora-mcp /usr/local/bin/agora-mcp

USER agora
WORKDIR /workspace
# AGORA_BIND=0.0.0.0 so Docker can publish the port; the server refuses to start that way
# unless AGORA_ADMIN_TOKEN (24+ characters) is set. Paid API keys are cleared by Agora before
# every CLI run anyway (ADR-0001) — never pass them in.
ENV AGORA_DATA_DIR=/data \
    AGORA_BIND=0.0.0.0 \
    AGORA_NO_UPDATE=1
VOLUME ["/data", "/workspace", "/home/agora/.claude", "/home/agora/.codex"]
EXPOSE 4717
HEALTHCHECK --interval=30s --timeout=5s --retries=3 \
  CMD curl -fsS http://127.0.0.1:4717/api/whoami || exit 1
ENTRYPOINT ["/usr/bin/tini", "--"]
CMD ["agora-server", "--port", "4717"]
