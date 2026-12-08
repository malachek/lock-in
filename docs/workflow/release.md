# CI/CD & releases

## Workflows (`.github/workflows/`)

| Workflow      | Trigger                         | Does                                                                                                                                                                       |
| ------------- | ------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `ci.yml`      | PRs, pushes to `main`           | Linux: privacy check, Biome, tsc, vitest, Vite build, rustfmt, clippy `-D warnings`, cargo test. macOS + Windows: engine/sensors tests and `os` feature build. Docs build. |
| `release.yml` | tag `v*`                        | `tauri-action` builds `.dmg` (Apple Silicon + Intel) and `.msi`/`.exe`, attaches to a **draft** prerelease                                                                 |
| `docs.yml`    | push to `main` touching `docs/` | Builds VitePress and deploys to GitHub Pages                                                                                                                               |
| `claude.yml`  | `@claude` in issues/PRs         | Claude Code works the request in CI, following CLAUDE.md                                                                                                                   |
| Dependabot    | weekly                          | Grouped cargo + npm updates, monthly actions                                                                                                                               |

## Cutting a release

1. Bump `version` in `apps/desktop/src-tauri/tauri.conf.json` and `Cargo.toml` (workspace).
2. Merge to `main`, then `git tag v0.2.0 && git push origin v0.2.0`.
3. Review the draft release, test installers, publish.

## Signing (when ready to ship to students)

- **macOS:** Apple Developer account. Secrets: `APPLE_CERTIFICATE` (base64 .p12),
  `APPLE_CERTIFICATE_PASSWORD`, `APPLE_SIGNING_IDENTITY`, `APPLE_ID`,
  `APPLE_PASSWORD` (app-specific), `APPLE_TEAM_ID`. Enables notarization.
- **Windows:** an OV/EV code-signing cert or Azure Trusted Signing; configure
  `bundle.windows` in `tauri.conf.json`.
- **Auto-update:** add `tauri-plugin-updater` + signing keypair (roadmap).
