# Agora's sandbox runner: where the builder's CLI and the verify command run when
# 「在 Docker 容器裡執行實作」 is on (docs/tech/19-docker-and-security.md). Built by Agora itself
# (設定 → 隔離執行 → 建立執行環境) with `docker build -t agora-runner:1 -`; no build context, so
# nothing from your disk is copied into the image.
FROM node:22-bookworm-slim

# Toolchains most projects' tests need. Add your own in a derived image if a project needs more.
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates git python3 python3-pip python3-venv python3-pytest curl \
 && rm -rf /var/lib/apt/lists/*

# The two coding agents. Logins are not baked in: Agora mounts copies of yours per run.
RUN npm install -g @anthropic-ai/claude-code @openai/codex && npm cache clean --force

# The mounted worktree belongs to another uid; its .git points to a host path, so git history may
# be unavailable inside (Agora computes the diff on the host).
RUN git config --system --add safe.directory '*'

RUN useradd --create-home --uid 10001 agora && mkdir -p /work && chown agora:agora /work
USER agora
ENV HOME=/home/agora PYTHONIOENCODING=utf-8 PYTHONUTF8=1
WORKDIR /work
LABEL org.agora.runner="1"
