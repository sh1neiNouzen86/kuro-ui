# 祭 kuro-ui — Adaptive Native Desktop UI Backbone (Omatsuri Festival)

A zero-slop, native **Rust + Direct2D / DirectWrite** desktop UX/UI framework template built for **Windows 7, 10, and 11**, paired with **TOML-configurable themes**, a **C99 ABI**, and a **Penpot Design Tokens + Vector Design System pack**.

---

## Architecture

- **`crates/kuro-ui`** — Reusable desktop UI backbone:
  - **Adaptive Layout Engine** (`layout.rs`): `Compact (<640dp)` icon rail + 1-col stack, `Medium (640–960dp)` sidebar + 2-col grid, `Expanded (≥960dp)` wide sidebar + 3–4 col grid.
  - **Configurable Theme & Token System** (`theme.rs` + `themes/*.toml`):
    - **Omatsuri Night** (Sumi Ink `#141210` × Torii Vermilion `#E04F33` × Chōchin Lantern Gold `#E8A849`)
    - **Omatsuri Washi** (Warm Washi Paper `#F7F3EC` × Sumi Ink `#1C1814` × Deep Vermilion `#C93B21`)
    - **System (Auto)** (live `WM_SETTINGCHANGE` OS Dark/Light sync)
    - **Native Dark**, **Crisp Light**, **macOS Graphite**, **Tokyo Night**
    - Hot-load or export any custom theme via TOML (`Theme::from_toml_str` / `Theme::to_toml_string`).
  - **Hardware Direct2D / DirectWrite Canvas** (`canvas.rs`): Crisp ClearType typography, Per-Monitor V2 DPI with Win7 `SetProcessDPIAware` fallback, dynamic Win10/11 dark titlebar via `dwmapi.dll`.
  - **Modern Component Kit** (`widgets.rs`): `nav_sidebar`, `card`, `metric_tile`, `button` (4 variants), `badge`, `segmented_control`, `toggle_row`, `progress_bar`, `slider`, `banner`, `data_table`.
- **`crates/kuro-ffi`** — Stable C99 ABI (`kuro_ui_ffi.dll` + `include/kuro_ui.h`) exporting theme resolution, TOML export, OS dark-mode detection, and responsive breakpoint calculations.
- **`crates/kuro-demo`** — Ready-to-clone desktop app template showcasing all 4 views (`Overview`, `Components`, `Data & Rules`, `Themes`).
- **`design/penpot/`** — Ready for live Penpot editing:
  - `omatsuri-tokens.json` — W3C DTCG / **Penpot Design Tokens** (all 6 theme sets + spacing + radius + typography + breakpoints).
  - `omatsuri-design-system.svg` — Multi-artboard vector board (Expanded Dark, Compact Rail, Washi Light, Token Swatch Matrix) ready to drag-and-drop directly into `design.penpot.app`.

---

## Build & Run

```powershell
.\scripts\build.ps1
.\dist\kuro-demo.exe
```

Shortcuts inside `kuro-demo`: **`Ctrl+1..4`** switch pages · **`Ctrl+T`** cycle themes live.

---

## Packages & Releases

- **Rust crate (Git dependency):**
  ```toml
  [dependencies]
  kuro-ui = { git = "https://github.com/sh1neiNouzen86/kuro-ui.git", tag = "v0.2.0", version = "0.2.0" }
  ```
- **GitHub Releases (`v*.*.*` tag):**
  - Windows x64: `kuro-demo.exe`, `kuro_ui_ffi.dll`, `kuro-ui-sdk-<ver>-windows-x86_64.zip` (Authenticode SHA-256 + RFC 3161 timestamped)
  - Linux x86_64: `kuro-demo-<ver>-linux-x86_64`, `.tar.gz`, `.deb`, `.rpm`, `.pkg.tar.zst`, `.apk`, `kuro-ui-<ver>.crate`, `kuro-ffi-<ver>.crate` (GPG detached `.asc` signatures)
  - Checksums: unified `SHA256SUMS` + `SHA256SUMS.asc`
- **GitHub Packages (GHCR OCI artifact):**
  ```sh
  oras pull ghcr.io/sh1neiNouzen86/kuro-ui-sdk:0.2.0
  ```
- **Verify downloads:**
  ```sh
  sha256sum -c SHA256SUMS
  gpg --verify SHA256SUMS.asc SHA256SUMS
  ```
- **Required secrets for signed tag releases:** `SIGNING_CERT_BASE64`, `SIGNING_CERT_PASSWORD`, `LINUX_GPG_PRIVATE_KEY` (optional `LINUX_GPG_KEY_ID`, `LINUX_GPG_PASSPHRASE`). Release workflow refuses to publish unsigned tag artifacts.
