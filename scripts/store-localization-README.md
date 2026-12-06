# PDFnorris Windows localization smoke and screenshots

The workflow checks the real Windows release executable, not an egui test
harness or mock-up. No package is installed or submitted. It opens only
generated PDFs, and PNGs contain only an unobstructed app client area.

## Running

- `windows-2025` is the hosted default. The PR job is restricted to the
  same-repository `codex/pdfnorris-i18n-en-es` branch and never uses a shared
  desktop runner or secrets. The dispatch option `pdfnorris-desktop` is for
  a dedicated, expendable, interactive Windows x64 VM/runner with that label.
  Do not point it at anyone's work PC or personal desktop.
- A manual GitHub dispatch requires the workflow file on the default branch.
  Until then, the restricted PR trigger or the local VM command below is the
  entry point.
- Use an unlocked session with a visible 1920×1080 display at 100% scale, a
  normal English Windows system image if available, and functioning WGL/OpenGL.
  Windows Agent-as-Service/session 0, disconnected desktops, missing GL support,
  or displays too small for the actual app client area cannot certify captures.
  The workflow probes session and display and will not produce resized, blank
  or synthesized evidence instead. A 1366×768 desktop with a visible taskbar
  can still be too small; the minimum is 1366×768 **inside** the application.
- On a dedicated VM, from the repository root with Python 3.12 and the app
  compiled with the release flags, run:

  ```powershell
  powershell.exe -NoProfile -STA -File scripts/store-localization-windows.ps1 -Executable target-release/release/pdfnorris.exe -OutputDirectory test-output/store-localization
  ```

  `-Preflight` can probe a session without building/running the app.
  `-AllowSmokeOnly` makes an interactive lower-resolution run report
  dialog verification without screenshots. It does not turn a failed dialog
  test, missing input desktop or an occluded screenshot into success.
- The script seeds app-owned `language.json` in a fresh temporary profile per
  locale. It verifies welcome and edit labels via Windows UI Automation, then
  opens the synthetic PDF and saves a separate copy using the actual Windows
  Open and Save As dialogs. It checks localized PDF filter text and that the
  original file is untouched. Windows shell chrome can stay in the OS display
  language. This is not a check of the preference picker or installed MSIX/WACK.

Expect four PNGs (`en-US-welcome.png`, `en-US-editing.png`,
`es-ES-welcome.png`, `es-ES-editing.png`) and `result.json`.
Review the PNGs visually before uploading them to any store. The automated
UIA and framebuffer checks do not prove all text fits or is translated.

For a Store candidate, manual dispatch can also set `build_msix_candidate`.
It defaults to false and never runs on a PR. It enforces all the runtime and
four real PNG checks above, packages the exact same executable, and reopens
the unsigned MSIX to verify its hash, publisher, and fr-FR/en-US/es-ES
manifest resources. It rejects a package version that does not match the
release executable (Store revision zero). Check Partner Center's current
version separately. The artifact does not upload to Microsoft or confer
certification; do not promote it without an installed Windows test and review.
