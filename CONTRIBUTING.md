# Contributing to `guardfold`

> Preview build: research code, no stability, compatibility or support guarantee. Record the source and licence of any code you did not write in `ATTRIBUTION.md`; do not add performance numbers without a claim row (receipt, control, same-data baseline).

`guardfold` is the Webfold substrate for split-conformal admission
guard + model-tier switchyard. The project is licensed under
[Apache-2.0](./LICENSE) (the Webfold standard). Contributions
follow the same rules as the rest of the Webfold ecosystem.

## Code of conduct

By participating, you agree to the Webfold project-wide terms: the
benches pass before PRs land, the bench's drift detector does not
fire, and `[Unreleased]` in `CHANGELOG.md` describes every
user-visible change.

## Development setup

```bash
git clone https://github.com/webfold-ai/guardfold.git
cd guardfold
cargo build --release
cargo test --release
```

The library crate (`src/`) is zero-deps. Do not add non-test deps to the
library crate without a `[features]` gate.

## Semver

`guardfold` follows strict semver:

- **Major** bump for any `Guard` API breakage (constructor signature,
  `Guard::admit` return type, `GuardError` variants, or `Sketch::of`
  hashing).
- **Minor** for any new public surface (struct, function, module).
- **Patch** for documentation, internal refactors, and CI changes.

`Switchyard`'s tier ordering is also semver-tracked; reordering
tiers is a major.

## Commit messages

Conventional Commits, scoped to the affected crate:

- `guard:` — for changes to the library crate.
- `ci:` / `docs:` / `meta:` — for tooling, docs, and ops.

Examples:
```
guard: fix Guard::admit to clamp α to (0, 1000) when out of range
bench: rewrite cases.ndjson in wirefold codec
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
same [Apache-2.0](./LICENSE) terms as the rest of the project.

## Codeowners

`.github/CODEOWNERS` lists the maintainers per directory. New
files in `src/` require a `guard:` maintainer.

## Commit sign-off

For new contributions, read the [Developer Certificate of Origin 1.1](DCO) and add your own sign-off to each commit you submit. Contributions stay under the existing open-source license applicable to the files. You retain your copyright. The DCO requires no separate CLA, copyright assignment, additional patent waiver or general permission to relicense your work.

Sign only when you can certify one of clauses (a)–(c) and acknowledge clause (d). Check any employer or third-party rights that affect your authority to submit the work. Use your own contributor details with Git:

```sh
git commit -s
```

Git adds a trailer like this fictional example:

```text
Signed-off-by: Example Contributor <contributor@example.invalid>
```

For your own most recent unpublished commit, use `git commit --amend --no-edit -s`. For a shared branch or an open pull request, ask a maintainer how to correct a missing sign-off while preserving shared history. Only the contributor can certify their authority. Never add a sign-off on behalf of another person or automatically sign third-party, bot or AI-assisted work.

The trailer records this certification. Cryptographic signing, tests, review and security reporting follow the repository's existing procedures. The policy applies prospectively and leaves earlier commits and agreements intact.
