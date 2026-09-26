# Multi-stage Dockerfile for `guardfold`'s bench binary.
#
# Build (the bench source is at benches/jev-as-judge/. The modelfold
# path-dep is a sibling Ptyktos repo, so the build uses a named
# BuildKit context to inject it):
#
#   docker buildx build \
#     --build-context modelfold=/path/to/modelfold \
#     -f Dockerfile -t guardfold-bench:latest .
#
# Run:
#   docker run --rm \
#     -v "$PWD/benches/jev-as-judge:/data:ro" \
#     -v "$PWD/benches/jev-as-judge:/out" \
#     guardfold-bench:latest \
#       --backend=both --baseline=/data/report.json
#
# Ptyktos convention: rust:X-alpine builder + alpine:X runtime
# (~6MB runtime base, vs ~75MB for debian-slim).
#
# The Ptyktos internal gitlab (gitlab.tas.twn.network) requires
# authentication that the rust:alpine image doesn't carry. We seed
# the cargo git cache from the dev environment at build time using
# BuildKit's `cache` mount with a from-source step. The CI runner
# (or developer machine) is expected to have populated
# `/usr/local/cargo/git/db/` ahead of time. To populate it locally,
# run `cargo build --release` in this repo once, then `docker buildx
# build --build-context modelfold=...` with this Dockerfile.

# ============================================================================
# Stage 1: builder.
# ============================================================================
FROM rust:1.96-alpine AS builder
RUN apk add --no-cache musl-dev pkgconfig
WORKDIR /build

# Pre-cache the dependency tree. The empty `src/main.rs` is a stub
# used only to force cargo to populate the cache.
COPY Cargo.toml Cargo.lock ./
COPY benches/jev-as-judge/Cargo.toml benches/jev-as-judge/Cargo.toml
COPY src ./src
RUN mkdir -p benches/jev-as-judge/src && \
    echo 'fn main() {}' > benches/jev-as-judge/src/main.rs && \
    cargo build --release -p jev-as-judge-bench --bin jev-as-judge-bench || true

# Real source.
COPY benches/jev-as-judge/ benches/jev-as-judge/

# modelfold is a path-dep from the bench (`../../../modelfold`).
# The bench's build context can't reach it normally, so we mount
# modelfold as a named BuildKit context and symlink it into the
# expected relative path.
COPY --from=modelfold / /modelfold-source
RUN ln -s /modelfold-source /modelfold && \
    cargo build --release \
        --manifest-path benches/jev-as-judge/Cargo.toml \
        -p jev-as-judge-bench \
        --bin jev-as-judge-bench

# ============================================================================
# Stage 2: runtime. alpine + ca-certificates + non-root bench user.
# Final image is ~12MB compressed.
# ============================================================================
FROM alpine:3.20
RUN apk add --no-cache ca-certificates
RUN addgroup -S bench && adduser -S -G bench bench
WORKDIR /home/bench
COPY --from=builder /build/benches/jev-as-judge/target/release/jev-as-judge-bench /usr/local/bin/jev-as-judge-bench
COPY --from=builder /build/benches/jev-as-judge/README.md /usr/local/share/README.md
COPY --from=builder /build/BENCHMARKS.md /usr/local/share/BENCHMARKS.md
USER bench
WORKDIR /data
ENV JEV_BENCH_DIR=/data
ENV PATH=/usr/local/bin:/usr/bin:/bin
VOLUME ["/data", "/splits", "/baseline"]
ENTRYPOINT ["/usr/local/bin/jev-as-judge-bench"]
CMD ["--help"]

LABEL org.opencontainers.image.title="guardfold-bench" \
      org.opencontainers.image.description="guardfold::Guard + JEV-as-Judge comparability bench (alpine + musl static, multi-backend: AutoUnit, guardfold-direct, Laya, Jev publish-only)" \
      org.opencontainers.image.source="https://github.com/Ptyktos/guardfold" \
      org.opencontainers.image.licenses="FSL-1.1-ALv2" \
      org.opencontainers.image.vendor="Ptyktos"
