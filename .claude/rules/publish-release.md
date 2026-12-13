# Rule: Publish a Release

## When to follow this rule

The user asks you to publish a new version of `aether-lang` to crates.io.

Publishing is permanent. A published version can be yanked. It can never be deleted or reused. Never publish unless the user asks for it.

If the user only wants a commit or a push, stop. Do not use this rule.

## Steps

1. **Confirm what "publish" means.** Ask which one: a crates.io release, a GitHub release, the docs site, or only a push. Ask which version: patch or minor.
2. **Check the registry.** The crate must be owned by the user, and the new version must not exist.

   ```bash
   curl -s https://crates.io/api/v1/crates/aether-lang -H "User-Agent: release-check" \
     | python3 -c "import json,sys; c=json.load(sys.stdin); print(c['crate']['max_version'], [v['num'] for v in c['versions']][:5])"
   ```

3. **Land the code first.** Commit every fix. Run `cargo fmt --check`, `cargo clippy`, and `cargo test -- --test-threads=1`. All must pass.
4. **Bump the version.** Change these, then run `cargo check` so `Cargo.lock` follows:
   - `version` in `Cargo.toml`
   - both `Version` lines in `docs/index.md`
   - the test count and `Last Updated` date in `docs/index.md`
5. **Check the package contents.**

   ```bash
   cargo package --list --allow-dirty
   ```

   The list must hold source, tests, examples, and docs only. It must not hold prebuilt binaries (`*.dylib`, `*.so`, `*.dll`), `.DS_Store`, data files, or secrets. Remove strays with `exclude` in `Cargo.toml`. Compare the size with the last release. A large jump means something is wrong.
6. **Commit** as `release: X.Y.Z`. The tree must be clean. Untracked files also count as dirty.
7. **Dry run.**

   ```bash
   cargo publish --dry-run
   ```

   It must end with `aborting upload due to dry run`. A yanked-dependency warning does not block a release.
8. **Push `main`** so the repository matches the crate.
9. **Publish.**

   ```bash
   cargo publish
   ```

10. **Verify.** Run the step 2 command again. `max_version` must equal the new version.

## If publish fails with 403

`403 Forbidden: authentication failed` means the crates.io token is missing or expired. Nothing was uploaded.

Ask the user to run `! cargo login` themselves. Then repeat step 9.

Never open `~/.cargo/credentials.toml`. Never print a token. Never put a token in a command.

## What not to do

- Do not use `--allow-dirty` with the real `cargo publish`.
- Do not publish a version you have not dry-run.
- Do not yank, delete, or republish a version to fix a mistake. Bump to the next patch instead.
- Do not tag the release or create a GitHub release unless the user asks.
- This rule covers the root crate `aether-lang` only. Do not publish the plugin crates under `plugins/` or `aether-plugin/` unless the user asks.

## Check your work

```bash
git status --short                     # must print nothing
cargo publish --dry-run 2>&1 | tail -3 # must say: aborting upload due to dry run
```

See `.claude/rules/create-doc.md` if the release adds a new doc.
