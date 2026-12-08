# Changelog

All notable changes to this extension are documented here. Versions follow
[Semantic Versioning](https://semver.org/).

## [1.0.0] - 2026-12-08

First public release.

- **Admin → Tab Visibility** page listing every server tab, the panel's own and those added by extensions.
- Per tab: limit it to chosen nests, and hide it on chosen eggs (even inside an allowed nest).
- Servers load their hidden-tab list together with the server, so hidden tabs never flash up in the sidebar.
- Reading rules needs `nests.read`; saving needs `settings.update`. Saves are recorded in the admin activity log.
