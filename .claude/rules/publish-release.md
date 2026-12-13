# Rule: Publish a Release

## When to follow this rule

The user asks you to publish a new version of `aether-lang`.

A release has two parts:

1. **crates.io.** A published version can be yanked. It can never be deleted or reused.
2. **A git tag `vX.Y.Z`.** Pushing the tag starts `.github/workflows/release.yml`. That workflow builds binaries for macOS arm64, Linux x86, and Windows x86. It then creates a public GitHub release with generated notes.

Never publish unless the user asks for it.

If the user only wants a commit or a push, stop. Do not use this rule.

## Steps

1. **Confirm what "publish" means.** Ask which one: a full release (crates.io, tag, GitHub release), the docs site, or only a push. Ask which version: patch or minor.
2. **Check the registry and the tag.** The crate must be owned by the user. The new version and its tag must not exist yet.

   ```bash
   curl -s https://crates.io/api/v1/crates/aether-lang -H "User-Agent: release-check" \
     | python3 -c "import json,sys; c=json.load(sys.stdin); print(c['crate']['max_version'], [v['num'] for v in c['versions']][:5])"
   git tag --list vX.Y.Z              # must print nothing
   git ls-remote --tags origin vX.Y.Z # must print nothing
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
9. **Publish to crates.io.**

   ```bash
   cargo publish
   ```

   If this fails, stop. Do not tag. See "If publish fails" below.
10. **Verify.** Run the step 2 registry command again. `max_version` must equal the new version.
11. **Tag the release.** Tag the commit you published. Use an annotated tag named `vX.Y.Z`. The workflow matches `v*`.

    ```bash
    git tag -a vX.Y.Z -m "aether-lang X.Y.Z"
    ```

12. **Push the tag.** This starts the release workflow and creates the public GitHub release.

    ```bash
    git push origin vX.Y.Z
    ```

13. **Watch the workflow.** Check that all three builds and the release job pass. `gh` may be logged into a different host. Run `gh auth status` first. If it is not logged into github.com, ask the user to open the Actions tab at `https://github.com/valarpirai/aether/actions`.

## If publish fails

`403 Forbidden: authentication failed` means the crates.io token is missing, expired, or lacks the `publish-update` scope. Nothing was uploaded.

Ask the user to run `! cargo login` themselves. Then repeat step 9.

Never open `~/.cargo/credentials.toml`. Never print a token. Never put a token in a command.

## What not to do

- Do not tag before `cargo publish` has succeeded and step 10 has passed. A tag push creates a public release at once.
- Do not move, delete, or re-push a tag. A re-pushed tag starts the workflow again.
- Do not create the GitHub release by hand. The workflow creates it.
- Do not use `--allow-dirty` with the real `cargo publish`.
- Do not publish a version you have not dry-run.
- Do not yank, delete, or republish a version to fix a mistake. Bump to the next patch instead.
- This rule covers the root crate `aether-lang` only. Do not publish the plugin crates under `plugins/` or `aether-plugin/` unless the user asks.

## Check your work

```bash
git status --short                      # must print nothing
cargo publish --dry-run 2>&1 | tail -3  # before publishing: must say "aborting upload due to dry run"
git ls-remote --tags origin vX.Y.Z      # after step 12: must print the new tag
```

See `.claude/rules/create-doc.md` if the release adds a new doc.
