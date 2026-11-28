# Face Crop Studio Web (Leptos)

Landing page for [Face Crop Studio](https://github.com/gregorycarnegie/face-crop-studio), built with the `leptos` Rust crate (CSR mode) and served by Trunk.

## Project Layout

- `src/app.rs` top-level app composition
- `src/components/` section-level Leptos components (`NavBar`, `HeroSection`, etc.)
- `src/hooks/mod.rs` browser behavior hooks (scroll reveal observer)
- `style.css` external stylesheet loaded by Trunk
- `index.html` Trunk entrypoint
- `.github/workflows/ci.yml` build + smoke checks

## Prerequisites

- [Bun](https://bun.com/docs/installation) 1.4.5 (pinned in `package.json`) for dependency installation and scripts.
- Node.js 22.19 or newer for the Playwright and Lighthouse CLIs launched by Bun.
- Bash for the bundle-size check (`Git Bash` works on Windows).
- Rust toolchain installed
- `wasm32-unknown-unknown` target:

  ```bash
  rustup target add wasm32-unknown-unknown
  ```

- Trunk (for serving the WASM app):

  ```bash
  cargo install trunk
  ```

Install the locked tooling dependencies with `bun install --frozen-lockfile`. After changing dependencies, run `bun install` and commit the updated `bun.lock`.

## Run Locally (Browser)

1. Start the dev server:

   ```bash
   trunk serve --open
   ```

2. Trunk will print a local URL (usually `http://127.0.0.1:8080`).
3. Confirm the page loads and test:
   - navbar anchor links (`Features`, `Download`, `Donate`)
   - reveal animations while scrolling
   - crate pills in the architecture section (they should not keep an active state when clicked)

## Build Checks

- Native compile sanity check:

  ```bash
  cargo build
  ```

- Rust code quality gates:

  ```bash
  bun run lint:fmt
  bun run lint:clippy
  ```

  Or run all Rust checks in one command:

  ```bash
  bun run check:rust
  ```

- Smoke tests for key section IDs/content:

  ```bash
  cargo test
  ```

- WASM compile via Trunk:

  ```bash
  trunk build
  ```

- Browser E2E checks (Playwright):

  ```bash
  bun install --frozen-lockfile
  bunx --no-install playwright install --with-deps chromium
  bun run e2e
  ```

- Responsive QA checks at `320`, `375`, `768`, `1024`, `1440`:

  ```bash
  bun run e2e:responsive
  ```

- Visual regression snapshots (desktop + mobile):

  ```bash
  bun run e2e:visual:update
  bun run e2e:visual
  ```

  First command captures baseline PNGs in `e2e/visual.spec.ts-snapshots/`; second command fails on unexpected diffs.

- Performance budget checks (bundle + Lighthouse thresholds):

  ```bash
  bun run perf:ci
  ```

  This runs a release build, enforces bundle budgets (`scripts/check_bundle_sizes.sh`), and applies Lighthouse assertions (`lighthouserc.json`).

## Notes

- `index.html` is the Trunk entry file for the Leptos version.
- CI runs `cargo fmt --check`, `cargo clippy -- -D warnings`, dependency audits (`bun audit --prod`, `cargo audit`), Rust build/tests, Trunk release build, performance checks, and Playwright tests on push/PR.

## Security Headers

- `index.html` includes meta-based security controls to keep local/dev behavior safe by default.
- Production deployments should enforce headers at the web server/CDN layer.
- A deploy header template is provided in `_headers` (copied into `dist/` by Trunk).

### Dependency Remediation Policy

1. CI fails on `bun audit --prod` high/critical findings and any `cargo audit` advisory.
2. Patch direct dependencies first (`bun update`, `cargo update -p <crate>`), then rerun full checks.
3. If a fix is unavailable, document the risk and mitigation in PR notes before merging.
4. Remove temporary exceptions once upstream patches are released.

## Contributing

### Architecture map

- Entry: `src/main.rs` mounts `App` from `src/app.rs`.
- Composition: `src/app.rs` wires top-level sections and global resources (fonts, main layout).
- Sections: `src/components/` contains each page section (`nav`, `hero`, `features`, `tech`, `download`, `donate`, `footer`, etc.).
- Behavior hooks: `src/hooks/mod.rs` owns browser behavior such as reveal observer logic.
- Styling: `style.css` is the shared stylesheet consumed by Trunk.
- Browser tests: `e2e/` includes functional, responsive, and visual Playwright coverage.

### Component conventions

- Keep sections isolated in `src/components/<section>.rs` and re-export from `src/components/mod.rs`.
- Prefer data-driven rendering via typed structs/static arrays plus `For` for repeated cards, tiers, and presets.
- Keep external links explicit with `target="_blank"` + `rel="noopener noreferrer"` where applicable.
- Maintain accessibility defaults: semantic landmarks, keyboard focus visibility, and `aria-label` for icon-heavy controls.
- Preserve reduced-motion behavior and avoid introducing mandatory animations.

### Test and check commands

- Rust checks:
  - `bun run check:rust`
- E2E + visual + responsive:
  - `bun run e2e`
  - `bun run e2e:responsive`
  - `bun run e2e:visual`
- Refresh visual baselines when intentional UI changes occur:
  - `bun run e2e:visual:update`
- Performance budgets:
  - `bun run perf:ci`

### Release checklist

1. Run `bun run check:rust`.
2. Run `bun run e2e` and confirm no unexpected failures.
3. If UI changed, run `bun run e2e:visual:update`, review snapshot diffs, then run `bun run e2e:visual`.
4. Run `bun run perf:ci` and confirm Lighthouse/bundle gates pass.
5. Run `trunk build --release` and verify `dist/` output is updated as expected.
6. Update docs/TODO if scope changed and prepare PR with a concise change summary.
