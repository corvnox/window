# Windows packaging skeleton

**Status: skeleton, not wired.** Cargo builds only the `window` binary; it does
not embed the application manifest, render the MSIX template, generate package
assets, or sign/build an MSIX. Nothing in this directory is consumed by
`Cargo.toml`, a `build.rs`, or CI today.

## Files

| File | Purpose |
| --- | --- |
| `window.manifest` | Win32 side-by-side application manifest template: `asInvoker` execution level, Windows 10/11 compatibility, Common Controls v6, PerMonitorV2 DPI awareness, long-path support and UTF-8 active code page. |
| `AppxManifest.xml.in` | MSIX package manifest template for a full-trust desktop app. `@VERSION@` and the `CN=Corvnox` publisher are placeholders. |

## Planned package layout

```text
Corvnox Terminal MSIX/
  AppxManifest.xml                    # rendered from AppxManifest.xml.in
  window.exe                          # release binary
  Assets/
    StoreLogo.png                     # planned; not present yet
    Square150x150Logo.png             # planned; not present yet
    Square44x44Logo.png               # planned; not present yet
    Wide310x150Logo.png               # planned; not present yet
```

## Not wired

- `window.manifest` is not embedded into `window.exe`; there is no
  `build.rs`/resource script. None of the settings in this file are applied
  by the current build.
- No MSIX assets exist; the `Assets\*.png` paths in
  `AppxManifest.xml.in` are placeholders.
- `Identity Publisher` must match the signing certificate subject, and
  `ProcessorArchitecture` is fixed to `x64`; both need revisiting for real
  packaging and other architectures.
- No signing, Store submission, or WinGet manifest is produced from this
  repository.

The Windows host and ConPTY backend are still skeletons
(`src/hosts/windows.rs`, `platform/src/windows/`); see the repository README
and `docs/` for the current supported platform.
