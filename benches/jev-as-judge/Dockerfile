# Bench-member Dockerfile. Same shape as the parent `guardfold/Dockerfile`
# but standalone (does not require the parent workspace to build).
#
# Build:
#   docker buildx build \
#     --build-context modelfold=/path/to/modelfold \
#     -f benches/jev-as-judge/Dockerfile \
#     -t jev-as-judge-bench .
#
# Run:
#   docker run --rm \
#     -v "$PWD/benches/jev-as-judge:/data:ro" \
#     jev-as-judge-bench --backend=both --baseline=/data/report.json
#
# Ptyktos convention: rust:alpine builder + alpine runtime.

FROM rust:1.96-alpine AS builder
RUN apk add --no-cache musl-dev pkgconfig
WORKDIR /build

# Pre-cache the dependency tree.
COPY Cargo.toml Cargo.lock ./
RUN mkdir -p src && echo 'fn main() {}' > src/main.rs && \
    cargo build --release --bin jev-as-judge-bench || true

COPY src ./src
# modelfold is a path-dep from the bench; mount it via build-context.
COPY --from=modelfold / /modelfold-source
RUN ln -s /modelfold-source /modelfold && \
    cargo build --release --bin jev-as-judge-bench

FROM alpine:3.20
RUN apk add --no-cache ca-certificates
RUN addgroup -S bench && adduser -S -G bench bench
WORKDIR /home/bench
COPY --from=builder /build/target/release/jev-as-judge-bench /usr/local/bin/jev-as-judge-bench
COPY README.md /usr/local/share/README.md
USER bench
WORKDIR /data
ENV JEV_BENCH_DIR=/data
ENTRYPOINT ["/usr/local/bin/jev-as-judge-bench"]
CMD ["--help"]

LABEL org.opencontainers.image.title="jev-as-judge-bench" \
      org.opencontainers.image.description="Comparability harness for guardfold::Guard against TypeSafe/Jev, Laya, and modelfold::auto::AutoUnit (alpine + musl static)" \
      org.opencontainers.image.source="https://github.com/Ptyktos/guardfold" \
      org.opencontainers.image.licenses="FSL-1.1-ALv2" \
      org.opencontainers.image.vendor="Ptyktos"
