# macOS packaging skeleton

**Status: skeleton, not wired.** Cargo builds only the `window` binary; it
does not render `Info.plist.in`, assemble a `.app` bundle, or run signing or
notarization. Nothing in this directory is consumed by `Cargo.toml`, a
`build.rs`, or CI today.

## Files

| File | Purpose |
| --- | --- |
| `Info.plist.in` | Bundle `Info.plist` template. `@VERSION@` is a placeholder for `CFBundleShortVersionString` and `CFBundleVersion` (for example `0.1.0`). |

## Planned bundle layout

```text
Corvnox Terminal.app/
  Contents/
    Info.plist                        # rendered from Info.plist.in
    PkgInfo                           # optional: "APPL????"
    MacOS/
      window                          # release binary (cargo build --release)
    Resources/
      CorvnoxTerminal.icns            # planned icon; not present yet
```

`CFBundleExecutable` is `window`, matching the `[[bin]] name = "window"` in
`Cargo.toml`. `CFBundleIdentifier` is `org.corvnox.window`.
`LSMinimumSystemVersion` (`13.0`) is a placeholder to revisit once the native
macOS backend has a tested minimum.

## Not wired

- No script renders `Info.plist.in` or substitutes `@VERSION@`.
- No icon asset is included, and `Info.plist` has no `CFBundleIconFile` key
  until one exists.
- No entitlements file or hardened-runtime configuration is defined.
- No signing, notarization, or stapling is performed or scripted from this
  repository; those release steps are future work and must not be treated as
  available.

The macOS host itself is still a skeleton (`src/hosts/macos.rs`); see the
repository README and `docs/` for the current supported platform.
