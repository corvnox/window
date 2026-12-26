# Linux packaging skeleton

**Status: skeleton, not wired.** Cargo builds only the `window` binary; no
install script, packaging recipe, or CI step installs the desktop entry.

## Files

| File | Purpose |
| --- | --- |
| `window.desktop` | Desktop entry template (`Type=Application`, `Exec=window`, terminal emulator category). |

## Not wired

- `window.desktop` is not installed into `$XDG_DATA_HOME/applications` by this
  repository. `Exec=window` assumes a `window` binary on `PATH`.
- No icon asset, AppStream metadata, or MIME/desktop validation is included.
- The Linux host itself is implemented in `src/hosts/linux.rs`; see the
  repository README for runtime details.
