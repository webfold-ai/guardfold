# Contributing to `guardfold`

`guardfold` is the Ptyktos substrate for split-conformal admission
guard + model-tier switchyard. The project is dual-licensed under
[FSL-1.1-ALv2](./LICENSE) (the Ptyktos standard). Contributions
follow the same rules as the rest of the Ptyktos ecosystem.

## Code of conduct

By participating, you agree to the Ptyktos project-wide terms: the
benches pass before PRs land, the bench's drift detector does not
fire, and `[Unreleased]` in `CHANGELOG.md` describes every
user-visible change.

## Development setup

```bash
git clone https://github.com/Ptyktos/guardfold.git
cd guardfold
cargo build --release
cargo test --release
```

The library crate (`src/`) is zero-deps. The bench member
(`benches/jev-as-judge/`) pulls in `hashtrinity` + `modelfold` for
the comparability harness; do not add non-test deps to the
library crate without a `[features]` gate.

## Semver

`guardfold` follows strict semver:

- **Major** bump for any `Guard` API breakage (constructor signature,
  `Guard::admit` return type, `GuardError` variants, or `Sketch::of`
  hashing). The `benches/jev-as-judge/` reader-facing schema is also
  semver-tracked.
- **Minor** for any new public surface (struct, function, module).
- **Patch** for documentation, internal refactors, and CI changes.

`Switchyard`'s tier ordering is also semver-tracked; reordering
tiers is a major.

## Commit messages

Conventional Commits, scoped to the affected crate:

- `guard:` — for changes to the library crate.
- `bench:` — for changes to `benches/jev-as-judge/`.
- `ci:` / `docs:` / `meta:` — for tooling, docs, and ops.

Examples:
```
guard: fix Guard::admit to clamp α to (0, 1000) when out of range
bench: rewrite cases.ndjson in hashtrinity codec
ci: release workflow tags `v*` and publishes to crates.io
```

## Pull requests

PRs land when:

1. `cargo build --release` is clean on the bench member.
2. `cargo test --release` is clean (6 unit tests pass).
3. The bench's `--drift-tolerance 1.0` against `report.json`
   reports CLEAN — i.e. no per-class F1 regression > 1pp.
4. `[Unreleased]` in `CHANGELOG.md` describes the change.

## Release process

Tagged on `main` by maintainers:

- `git tag v0.2.0` after a minor; `git push --tags`.
- A `release.yml` GitHub Action drafts the GitHub release from
  `CHANGELOG.md` `[Unreleased]` content.
- `cargo publish` from the workspace root is the final step; this
  fails closed if `guardfold/Cargo.toml` `publish = false` is
  accidentally set.

## License

By contributing, you agree your contributions are licensed under the
same [FSL-1.1-ALv2](./LICENSE) terms as the rest of the project.
The Future License clause converts contributions to Apache 2.0 on
2030-01-01 alongside the rest of the codebase.

## Codeowners

`.github/CODEOWNERS` lists the maintainers per directory. New
files in `src/` require a `guard:` maintainer; new files in
`benches/jev-as-judge/scripts/` require a `bench:` maintainer.
