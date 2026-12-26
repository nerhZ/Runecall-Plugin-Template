# Runecall Plugin Template

A cloneable starter repository for building cross-platform **[Runecall](https://github.com/nerhZ/Runecall)** plugins in Rust, pre-wired with a 4-platform GitHub Actions release workflow (`windows-x86_64`, `windows-aarch64`, `linux-x86_64`, `linux-aarch64`).

[![Use this template](.github/assets/btn-use-this-template.svg)](https://github.com/nerhZ/Runecall-Plugin-Template/generate)

## Quick Start

1. **Create your repo:** Click the green **Use this template** button on GitHub (or clone this repo directly).
2. **Rename the starter identifiers:**
   - `Cargo.toml`: update `name`, `description`, and `version`.
   - `plugin.toml`: update `id`, `name`, `description`, `author`, `homepage`, `keyword`, and `[executable]` (keep forward slashes in `[executable]` paths).
   - `src/main.rs`: rename `MyPlugin`, `"My Plugin"`, `SAMPLE_ITEMS`, and the stderr prefix `runecall-my-plugin`.
   - `.github/workflows/release.yml`: update `BIN_NAME` to match `Cargo.toml`.
   - `LICENSE`: optionally update the copyright holder name.
3. **Build and test locally:**
   ```bash
   cargo test
   cargo build --release
   ```
4. **Load in Runecall:**
   - Open **Settings -> Plugins -> Installed -> Dev Folders**.
   - Add your project folder and click **Reload Plugins**.
   - Type `mp` (or your configured keyword) in Runecall to launch your plugin.
5. **Release on all 4 platforms:**
   - Ensure `version` in both `Cargo.toml` and `plugin.toml` matches the tag you are pushing (Runecall rejects installs where `index.json` and `plugin.toml` versions differ).
   ```bash
   git tag v0.1.0
   git push origin main v0.1.0
   ```
   GitHub Actions tests, builds, packages (bundling `plugin.toml`, the binary, and everything in `assets/`), and publishes all 4 platform `.zip` archives to the GitHub Release, then prints a ready-to-paste `artifacts` JSON block (with exact `sha256` and `size_bytes`) in the workflow job summary.
6. **Submit to the Marketplace:**
   - Open a PR adding your plugin entry to [`index.json`](https://github.com/nerhZ/Runecall-Plugins/blob/main/index.json) in **`nerhZ/Runecall-Plugins`** (make sure `permissions`, `version`, and `icon_url` match your plugin).
   - Contributors do **not** need `minisign` - the registry maintainer's workflow signs `index.json.minisig` automatically on merge.

## Documentation

Read **[`BUILDING_PLUGINS.md`](https://github.com/nerhZ/Runecall-Plugins/blob/main/BUILDING_PLUGINS.md)** for the full developer and AI-agent guide covering:

- Manifest schema and permission rules
- Declarative UI views (`ListView`, `GridView`, `DetailView`, `FormView`, `StatusBar`)
- Built-in SVG icons and theme-aware custom icons
- Host services (HTTP, OAuth 2.0 PKCE, encrypted secrets, cache, root search index)
- Marketplace submission and security requirements

## License

MIT
