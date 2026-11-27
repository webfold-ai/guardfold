# Multi-stage Dockerfile for `guardfold`'s bench binary.
#
# Build:
#   docker build -t guardfold-bench:latest .
#
# Run (auto-detects splits under benches/jev-as-judge/splits/):
#   docker run --rm -v "$PWD/benches/jev-as-judge:/data:ro" \
#     -v "$PWD/benches/jev-as-judge:/out" \
#     guardfold-bench:latest --backend=both --baseline=/data/report.json
#
# The container has no network egress — captures are operator-supplied
# (the operator runs `capture_laya.py` / `capture_jev.py` outside the
# image and binds the result in). The bench itself is offline-only.

# ============================================================================
# Stage 1: builder. Pinned to the same toolchain the bench's
# .cargo/config.toml / rust-toolchain would resolve to, so the in-image
# build matches the dev build byte-for-byte.
# ============================================================================
FROM rust:1.96.1-bookworm AS builder

WORKDIR /build

# Pre-cache the dependency tree. Copying Cargo.toml + the bench's
# Cargo.toml first lets `cargo build` resolve and cache every dep before
# we touch any source.
COPY Cargo.toml Cargo.lock ./
COPY benches/jev-as-judge/Cargo.toml benches/jev-as-judge/Cargo.toml
COPY src ./src
COPY benches/jev-as-judge/benches/jev-as-judge/ benches/jev-as-judge/benches/jev-as-judge/ 2>/dev/null || true
COPY benches/jev-as-judge/src ./benches/jev-as-judge/src 2>/dev/null || true

# Build a stub src/main.rs to populate the dep cache. Real build below
# reuses the cache.
RUN mkdir -p benches/jev-as-judge/src && \
    echo 'fn main() {}' > benches/jev-as-judge/src/main.rs && \
    cargo build --release -p jev-as-judge-bench --bin jev-as-judge-bench || true

# Real source. The bench lives in `benches/jev-as-judge/src/...`; the
# bin entry is `main.rs` resolved via `[[bin]] path = "main.rs"`.
COPY benches/jev-as-judge/ benches/jev-as-judge/

# Release build of the bench binary.
RUN cargo build --release \
        --manifest-path benches/jev-as-judge/Cargo.toml \
        -p jev-as-judge-bench \
        --bin jev-as-judge-bench

# ============================================================================
# Stage 2: runtime. `distroless` would be ideal but the Rust distroless
# image isn't published; debian-slim is small enough and has glibc for
# the modelfold dep. ~120MB final.
# ============================================================================
FROM debian:bookworm-slim AS runtime

# Non-root user for the bench.
RUN useradd --create-home --shell /bin/bash bench
WORKDIR /home/bench

# Copy just the binary and the README. Splits / captures are mounted
# in at run time; the image is read-only.
COPY --from=builder /build/benches/jev-as-judge/target/release/jev-as-judge-bench /usr/local/bin/jev-as-judge-bench
COPY --from=builder /build/benches/jev-as-judge/README.md /usr/local/share/README.md
COPY --from=builder /build/BENCHMARKS.md /usr/local/share/BENCHMARKS.md

USER bench
WORKDIR /data

ENTRYPOINT ["/usr/local/bin/jev-as-judge-bench"]
CMD ["--help"]

# Document the mount points. /data is the bench dir; /splits is the
# splits/ tree (read-only); /baseline is the pinned report.json
# (read-only).
VOLUME ["/data", "/splits", "/baseline"]

# The bench reads the splits from JEV_BENCH_DIR at runtime.
ENV JEV_BENCH_DIR=/data
ENV PATH=/usr/local/bin:/usr/bin:/bin

# No EXPOSE — the bench is a CLI, not a server.
# HEALTHCHECK not applicable.

LABEL org.opencontainers.image.title="guardfold-bench" \
      org.opencontainers.image.description="guardfold::Guard + JEV-as-Judge comparability bench, multi-backend (AutoUnit, guardfold-direct, Laya, Jev publish-only)" \
      org.opencontainers.image.source="https://github.com/webfold-ai/guardfold" \
      org.opencontainers.image.licenses="Apache-2.0" \
      org.opencontainers.image.vendor="Webfold"
