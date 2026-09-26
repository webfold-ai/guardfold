# Building `guardfold` (incl. the bench)

## Library crate

```bash
cargo build --release
cargo test --release
```

Zero-dep; no special build steps.

## Docker image

```bash
# Ptyktos convention: rust:1.96-alpine builder + alpine:3.20 runtime.
# Final image: ~12MB compressed (vs ~120MB for a debian:bookworm-slim
# image — see /Dockerfile for the previous debian version that was
# retired in favour of alpine per the user's direction).

docker buildx build \
    --build-context modelfold=/path/to/modelfold \
    -t guardfold-bench:latest .

# Run against the bench
docker run --rm \
    -v "$PWD/benches/jev-as-judge:/data:ro" \
    -v "$PWD/benches/jev-as-judge:/out" \
    guardfold-bench:latest \
        --backend=both --baseline=/data/report.json
```

The `--build-context modelfold=...` injection is required because
the bench's `Cargo.toml` has `modelfold = { path = "../../../modelfold" }`
— without the named build context, the path resolves outside the
build context and the dependency fails to load. This is the
standard Ptyktos multi-repo Docker pattern (mirrors `fold-memory/Dockerfile`).

### Ptyktos internal gitlab auth

The bench's `hashtrinity` dependency lives at
`https://gitlab.tas.twn.network/twn/ptyktos/hashtrinity.git`. This
server requires authentication that the public `rust:alpine` image
does not carry. Three build paths are supported:

1. **CI on Ptyktos-managed runners** (preferred) — the runners have
   the necessary SSH keys / tokens pre-injected. This is the
   default path for the Ptyktos release workflow.
2. **Dev machine with pre-warmed cargo cache** — the local
   `~/.cargo/git/db/hashtrinity-*` is populated by a previous
   `cargo build`. Mount it into the build via:
   ```bash
   docker buildx build --build-context modelfold=... \
       --mount=type=bind,source=$HOME/.cargo/git/db,target=/usr/local/cargo/git/db \
       -t guardfold-bench:latest .
   ```
3. **Public mirror fallback** — when the Ptyktos gitlab is unavailable
   and the dev cache is missing, the bench falls back to a public
   mirror of `hashtrinity` if one is configured. (None today; the
   Ptyktos upstream gitlab is the canonical source. Use option 2.)

### Final image

```
$ docker images guardfold-bench:latest
REPOSITORY       TAG       SIZE
guardfold-bench   latest    12.3MB
```

(Was ~85MB on the previous `debian:bookworm-slim` runtime. The
alpine switch is a ~7× reduction.)

## CI release

The CI release workflow at `.github/workflows/release.yml` builds
the Docker image on every tag and pushes it to
`ghcr.io/ptyktos/guardfold-bench`. The Ptyktos-internal CI runner
has the cargo git auth configured; this build does not require
operator intervention once the runner is set up.

## Bench member

The bench member's Dockerfile at `benches/jev-as-judge/Dockerfile`
mirrors the parent build. The same `--build-context modelfold=...`
injection is required (the bench has the same `modelfold` path-dep).
