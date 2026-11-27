# Bench-member-specific Dockerfile. Lives alongside the parent
# `guardfold/Dockerfile` (which is the canonical Docker build); this
# one is here for operators who only want the bench binary, not the
# whole guardfold crate tree.
#
# Build:  docker build -f benches/jev-as-judge/Dockerfile -t jev-as-judge-bench .
# Run:    docker run --rm -v "$PWD/benches/jev-as-judge:/data:ro" \
#            jev-as-judge-bench --backend=both --baseline=/data/report.json

FROM rust:1.96.1-bookworm AS builder
WORKDIR /build

# Workspace member context: the parent workspace lives one dir up.
COPY ../Cargo.toml ../Cargo.lock /build/
COPY ../src /build/src
COPY Cargo.toml Cargo.lock ./
COPY src ./src 2>/dev/null || true

# Dep cache warm-up via stub main.
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs && \
    cargo build --release --bin jev-as-judge-bench || true

# Real source.
COPY src ./src
RUN cargo build --release --bin jev-as-judge-bench

FROM debian:bookworm-slim
RUN useradd --create-home --shell /bin/bash bench
WORKDIR /home/bench
COPY --from=builder /build/target/release/jev-as-judge-bench /usr/local/bin/jev-as-judge-bench
COPY README.md /usr/local/share/README.md
USER bench
WORKDIR /data
ENV JEV_BENCH_DIR=/data
ENTRYPOINT ["/usr/local/bin/jev-as-judge-bench"]
CMD ["--help"]

LABEL org.opencontainers.image.title="jev-as-judge-bench" \
      org.opencontainers.image.description="Comparability harness for guardfold::Guard against TypeSafe/Jev, Laya, and modelfold::auto::AutoUnit" \
      org.opencontainers.image.source="https://github.com/webfold-ai/guardfold" \
      org.opencontainers.image.licenses="Apache-2.0" \
      org.opencontainers.image.vendor="Webfold"
