# Tab Visibility for Calagopus

[![Check](https://img.shields.io/github/actions/workflow/status/tyler-bravin/calagopus-tab-visibility/check.yml?style=for-the-badge&label=Check)](https://github.com/tyler-bravin/calagopus-tab-visibility/actions/workflows/check.yml)
[![Release](https://img.shields.io/github/v/release/tyler-bravin/calagopus-tab-visibility?style=for-the-badge)](https://github.com/tyler-bravin/calagopus-tab-visibility/releases/latest)
![Calagopus](https://img.shields.io/badge/Calagopus-1.2.10+-4C8DFF?style=for-the-badge)
![Rust](https://img.shields.io/badge/Rust-000000?style=for-the-badge&logo=rust&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=for-the-badge&logo=typescript&logoColor=white)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg?style=for-the-badge)](LICENSE)

A [Calagopus Panel](https://calagopus.com) extension that decides which server tabs show on which servers. Many extensions add tabs that only make sense for some games (plugin and mod installers, version changers, world maps), but they appear on every server. This adds an admin page where you pick, per tab, the **nests** it shows on, plus any **eggs** in those nests it should still be hidden on.

Package name: `dev.tylerbravin.tabvisibility` · Requires panel `>=1.2.10` · Tested on 1.2.11

<br>

<img src="./docs/screenshots/tab-visibility.png" alt="Tab Visibility admin page listing server tabs, with Files limited to the Minecraft nest and Databases hidden on the Bedrock egg">

---

### ✨ Key Features
* **Rules per Tab, by Nest**: Limit a tab to one or more nests, e.g. Plugins only on the "Minecraft" nest. Eggs added to that nest later are covered automatically.
* **Per-Egg Exceptions**: Hide a tab on specific eggs even inside an allowed nest, e.g. no Plugins on "Vanilla" or "Bedrock". Exceptions work on their own too: leave the nests empty to hide a tab on just a few eggs.
* **Works on Every Tab**: The list includes the panel's own tabs and any tab an extension adds, so it can tidy up third-party extensions that don't filter themselves.
* **No Flicker**: The hidden-tab list loads together with the server, so hidden tabs never flash up in the sidebar.
* **Plays Nicely with Egg Configurations**: The panel's own per-egg sidebar order still applies. A tab has to pass both to show.

---

### 💻 Technologies Used
* **Frontend**: TypeScript, React, Mantine, TanStack Query, using the panel's route interceptors and API request events
* **Backend**: Rust, Axum, SQLx (PostgreSQL), storing rules in the panel's extension settings
* **CI**: GitHub Actions. Builds inside a real panel checkout and packs releases with `panel-rs extensions export`

---

### 🧠 How It Works

**Rules.** Each rule is `{ path, nests, except_eggs }`, keyed by the tab's route path (`/files`, `/plugins`, ...). A tab is hidden on a server when the server's egg is in `except_eggs`, or when `nests` isn't empty and doesn't include the egg's nest. Rules are saved in the panel's settings table under the extension's package name, so they survive restarts and rebuilds.

**Backend.** Three routes:

| Route | Who | What |
| --- | --- | --- |
| `GET /api/admin/extensions/dev.tylerbravin.tabvisibility/rules` | `nests.read` | The rules, and every nest with its eggs |
| `PUT /api/admin/extensions/dev.tylerbravin.tabvisibility/rules` | `settings.update` | Replace the rules (logged as `tab-visibility:update`) |
| `GET /api/client/servers/{server}/extensions/dev.tylerbravin.tabvisibility/hidden` | Anyone who can open the server | The tab paths to hide on that server |

**Frontend.** A server route interceptor adds one more check to every tab's `filter`: is this tab's path in the current server's hidden list? The panel builds the sidebar right after it loads a server, so the list has to be there first. The extension listens to the panel's API request events and, for the request that loads a server, also fetches that server's hidden list. The server request only resolves once both are done.

> **This only tidies the sidebar.** A hidden tab can still be opened by typing its address, and the feature's own API still works. Use permissions to stop people using a feature.

---

### 🛠️ Installation

1. Download `dev_tylerbravin_tabvisibility.c7s.zip` from the [latest release](https://github.com/tyler-bravin/calagopus-tab-visibility/releases/latest). Each release also has a `.sha256` file to check the download against.
2. In the panel, go to **Admin → Extensions → Install extension** and upload the zip. The panel needs to run the `:heavy` image, which rebuilds itself with the extension.
3. Open **Admin → Tab Visibility** (under Nests & Eggs), set your rules and press **Save** (or Ctrl+S). Server pages pick up the change the next time they're opened.

To build the zip yourself, zip the **contents** of this repository (not the folder):
```powershell
tar.exe -a -c -f dev_tylerbravin_tabvisibility.c7s.zip --exclude node_modules Metadata.toml backend frontend
```

---

### 📁 Project Layout
```
Metadata.toml                        package name, display name, minimum panel version
backend/Cargo.toml                   Rust crate (dependencies come from the panel's workspace)
backend/src/lib.rs                   registers the routes and the settings
backend/src/rules.rs                 the rule type, the "is it hidden" check, settings storage
backend/src/admin.rs                 read and save rules
backend/src/client.rs                the hidden-tab list for one server
frontend/src/index.tsx               admin page route, tab filter, request hook
frontend/src/hidden.ts               loads the hidden list alongside the server
frontend/src/TabVisibilityPage.tsx   the admin page
```

---

### 🚀 Releasing
Every push runs the **Check** workflow, which builds the extension inside the latest panel release: frontend typecheck, lint, format and build, then `cargo fmt`, `clippy` and `test`.

1. Bump `version` in `backend/Cargo.toml`.
2. Add a `## [x.y.z] - date` section to [CHANGELOG.md](CHANGELOG.md).
3. Commit, then `git tag vX.Y.Z` and `git push --tags`.

The **Release** workflow packs the extension with the panel's own `panel-rs extensions export` and publishes a GitHub release with the zip, its `.sha256`, and that version's changelog as the notes.

---

### 📄 License
[MIT](LICENSE) © Tyler Bravin. See [CHANGELOG.md](CHANGELOG.md) for release history.
