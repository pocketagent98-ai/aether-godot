# AETHER GODOT Agent Rules
- Preserve existing repository files and user settings.
- Never read, print, modify, or expose GitHub Secrets.
- Do not change repository visibility or settings.
- Do not commit credentials, signing keys, private assets, or tokens.
- Work on feature branches; never force-push or rewrite main.
- Godot baseline: 4.8 Stable.
- Rust integration: GDExtension first; native Rust scripting is a separate future compiler/editor project.
- Sculta is GPL-3.0-or-later: connect only as an external MCP server. Never vendor, link, copy, or bundle its source or executable.
- SolidCraft and Manifold are separate adapters; audit pinned revisions and every transitive dependency.
- Do not claim builds or tests passed without actual CI evidence.
- Every change requires tests, license review, and a status report.

- CI must run formatting, compilation, unit tests and dependency/license checks before a release is marked complete.
