# rustypad in RustyFiles Settings

`rustyfiles-editor.patch` is a proposed change to **RustyFiles** for Windows.
It is separate from the rustypad executable and catalog. Installing rustypad
alone cannot add pages to the host.

Rebased on 2026-12-29 onto upstream `main`
[`bf12bb79`](https://github.com/gelenmedya/rustyfiles/commit/bf12bb7934bb2a8b9bd3da8c176888793aa9997a)
(earlier base: `e3a96bd`); `git apply --check` was clean in a temporary clone and
rustfmt parsed the patched file, but the full host crate was **not** compiled or
tested (network unavailable). The patch is optional, unmerged and not required
for rustypad 0.1.2. Its removal gate skips `--uninstall` for 0.1.0/0.1.1 and
runs it only for 0.1.2+ when the cleanup argument is valid; the catalog
`uninstall` field still needs maintainer coordination (see the rollout notes
below and `docs/INTEGRATION.md`).

The host already manages Start shortcuts for openable add-ons after
[PR #7238](https://github.com/gelenmedya/rustyfiles/pull/7238). The patch
uses the existing installed-add-on cache for the settings page and the Tools
button. Both write the same `text_editor_path` value, `addon:rustypad`, on
explicit selection. The host resolves the executable from the current install
record on each launch. Turning the switch off or successfully removing a
selected rustypad restores Automatic. Other editor choices survive removal.
Choose Automatic before going back to a build without this patch.

## Try it in a clean RustyFiles checkout

Use the base revision above or check for overlapping upstream changes first.
From the checkout in PowerShell, with `$patch` pointing at the absolute patch path:

```powershell
git apply --check $patch
git apply $patch
.\scripts\cargo-guard.cmd test -p rf-app --lib --locked -- rustypad addons_page settings_nav settings_spec settings_related settings_reset
.\scripts\cargo-guard.cmd build -p rf-app --bin rustyfiles --locked
```

Use the **test copy only**: from the rustypad checkout run
`.\scripts\test-addon.ps1 -RustyFilesExe <absolute-path-to-built-rustyfiles.exe>`.
This recreates `dist\test-addon`. Keep any needed test data elsewhere first.

1. Install rustypad. Check **Add-ons → rustypad → Open** and the editor switch.
2. Select Notepad, then rustypad under **System → Tools → Text editor (F4)**.
   Reopen the add-on page and check the same choice. Windows defaults stay unchanged.
3. Use F4 on two scratch files with spaces and non-ASCII names. Expect separate
   windows, the host look and language. Folders are skipped; the cap is 20 files.
4. Update and retest, then remove and check Automatic. Repeat removal with
   another editor selected and verify that it stays selected.
5. Test removal against a newer manifest naming `--uninstall`: released
   0.1.0/0.1.1 must skip that command. For later versions, a failed cleanup
   must leave the installation available for retry. See the [rollout notes](../docs/INTEGRATION.md#editor-integration-unreleased).

Update note: Installed rustypad can open files with F4 and has its own page under Add-ons.

Patch context is from RustyFiles, distributed under the [MIT license](LICENSE.rustyfiles).
