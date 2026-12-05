# Designs

| Design | Date | Author | Status | Components | Description |
| ------ | ---- | ------ | ------ | ---------- | ----------- |
| [Port `t` to Rust](./rust_port.md) | 2026-11-14 | sharpmist | Implemented | `src/`, `tests/`, `test/`, `install`, CI, `README.md`, `AGENTS.md`, EGM contracts | Replace the zsh script with one Rust program that runs on macOS, Linux and Windows. |
| [Install `t` with Homebrew](./homebrew.md) | 2026-11-14 | sharpmist | In progress | `.github/workflows/release.yml`, a Homebrew tap, `README.md` | Add `brew install sharpmist/tap/markdone` from the prebuilt release archives, with Tab completion left for the user to turn on. |
| [Start the day with `t plan`](./plan.md) | 2026-12-05 | sharpmist | Implemented | `src/`, `tests/`, `test/`, `shell/t.zsh`, `README.md`, EGM contracts | Add `t plan` to choose what Today holds from all open items, a reminder on `t list` once a list has been planned, and several items for `t today` and `t later` (#34). |
