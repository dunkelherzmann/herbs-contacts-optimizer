<p align="center">
  <img src="app/assets/icon-256.png" width="128" height="128" alt="Herb's Contacts Optimizer icon: two amber contact cards becoming one, on a dark rounded square">
</p>

<h1 align="center">Herb's Contacts Optimizer</h1>

<p align="center">
  <b>Cleans up address books, on macOS, Linux and Windows.</b><br>
  Finds duplicates, merges and repairs contacts, and moves them between vCard, CSV, Excel, LDIF, jCard and xCard.<br>
  Every change is shown first as a tick list; nothing is written until you save, and never over the file you opened.
</p>

<p align="center">
  <img alt="Rust" src="https://img.shields.io/badge/core-Rust-b7410e?style=flat-square&logo=rust">
  <img alt="macOS · Linux · Windows" src="https://img.shields.io/badge/macOS%20%C2%B7%20Linux%20%C2%B7%20Windows-1f6feb?style=flat-square">
  <a href="https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/dunkelherzmann/herbs-contacts-optimizer?style=flat-square&label=release&color=3a3a3a"></a>
  <a href="https://github.com/dunkelherzmann/herbs-contacts-optimizer/actions/workflows/check.yml"><img alt="Check" src="https://img.shields.io/github/actions/workflow/status/dunkelherzmann/herbs-contacts-optimizer/check.yml?branch=main&style=flat-square&label=check"></a>
  <img alt="MIT licence" src="https://img.shields.io/badge/licence-MIT-3a3a3a?style=flat-square">
</p>

<p align="center">
  <a href="https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases/latest"><img alt="Get the latest release" src="https://img.shields.io/badge/Get%20the%20latest%20release-1f6feb?style=for-the-badge&logo=github&logoColor=white" height="40"></a>
  <br>
  <sub>For macOS, Linux and Windows.</sub>
</p>

<p align="center">
  <a href="#downloads"><b>Download Herb's Contacts Optimizer</b></a> ·
  <a href="https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases">Releases</a> ·
  <a href="SPECIFICATION.md">Specification</a> ·
  <a href="https://github.com/dunkelherzmann">All of Herb's apps</a>
</p>

<br>

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/readme/window-dark.png">
    <img src="docs/readme/window-light.png" alt="Herb's Contacts Optimizer's window: the toolbar with Open, Save, Export, Find Duplicates, Wizard, Toolbox and New Contact; two address books on the left; six contacts in the middle, among them two Bob Stones and Chen Wei twice, once in different capitals; and Ana García's card on the right with her numbers, email, address, birthday, groups and note" width="100%">
  </picture>
  <br>
  <sub>An address book with duplicates to find: two Bob Stones, and Chen Wei twice in different capitals.</sub>
</p>

<p align="center">
  <a href="#how-it-works">How it works</a> ·
  <a href="#features">Features</a> ·
  <a href="#keyboard-shortcuts">Shortcuts</a> ·
  <a href="#formats">Formats</a> ·
  <a href="#install">Install</a> ·
  <a href="#downloads">Downloads</a> ·
  <a href="#build-from-source">Build</a> ·
  <a href="#status">Status</a>
</p>

<br>

<table>
  <tr>
    <td width="25%" valign="top">
      <h3>👥&nbsp;&nbsp;Duplicates</h3>
      Finds exact duplicates and contacts that are probably the same person, and merges them into one.
    </td>
    <td width="25%" valign="top">
      <h3>🛠️&nbsp;&nbsp;Repairs</h3>
      Fixes names in capitals, empty names, broken email addresses and numbers without a country code.
    </td>
    <td width="25%" valign="top">
      <h3>📇&nbsp;&nbsp;Every format</h3>
      Opens vCard, CSV, Excel, LDIF, jCard and xCard files, several at once, and saves each in its own format.
    </td>
    <td width="25%" valign="top">
      <h3>🔒&nbsp;&nbsp;Files only</h3>
      Connects to no account and sends nothing anywhere: download the file, clean it here, upload it again.
    </td>
  </tr>
</table>

<br>

## How it works

1. **Open** one or more contact files (⌘O), or drop them on the window. Each is an address book in the sidebar.
2. **Clean:** run the Wizard through every step in order, or one step from the Toolbox, or edit contacts by hand.
3. **Check:** every proposed change is a tick list, with the obvious ones ticked. Untick what you want to keep.
4. **Save** (⌘S): the changes go to a copy beside the file, `<name> - optimized.<extension>`, never over it.

## Features

- **Duplicates and similar contacts:** exact duplicates, repeated values inside one contact, and contacts that
  are probably the same person, merged into one rich contact or picked by hand.
- **Repairs:** fill in empty names, tidy names, fix capitals, add country codes, simplify numbers, find invalid
  contacts and missing information.
- **The Wizard** runs the steps one after another, with Skip on each and Undo All at the end; the **Toolbox** runs
  any one of them alone.
- **Editing:** contacts one by one or many at once, pictures included; copy or move them between address books,
  and merge whole address books.
- **Undo and Redo** for every change, up to fifty for each address book.
- **Backups:** before a saved copy is written over, the app keeps the earlier version, and Restore Backup brings
  it back.
- **Keep on Top** (the pin left of ☰) keeps the window above other apps' windows.

How each part works is in [SPECIFICATION.md](SPECIFICATION.md).

## Keyboard shortcuts

⌘ on a Mac, Ctrl on Linux and Windows. Each control's hover text names its shortcut; every command is under ☰.

| Keys | Does |
|---|---|
| ⌘O | Open a file |
| ⌘S | Save |
| ⇧⌘E | Export |
| ⌘N | New contact |
| ⌘F | Find |
| ⇧⌘F | Show or hide the filters |
| ⌘D | Find duplicates |
| ⌘A | Select all |
| ⌘Z, ⇧⌘Z | Undo, Redo (Ctrl+Y also redoes) |
| ⌫ (Del on Linux and Windows) | Delete the contact, after asking |
| ⌃⌘T | Keep on Top (Ctrl+Alt+T on Windows, Ctrl+Shift+T on Linux) |
| ⌘Q | Quit, after asking if something is unsaved |

## Formats

| Format | Extensions | Read | Write |
|---|---|---|---|
| vCard 2.1, 3.0, 4.0 | `.vcf`, `.vcard` | yes | 3.0 and 4.0 |
| CSV: Google, Outlook, Thunderbird and others | `.csv`, `.tsv`, `.txt` | yes | Google and Outlook layouts |
| Excel workbook | `.xlsx` | yes | yes |
| LDIF (Thunderbird, LDAP directories) | `.ldif`, `.ldi` | yes | yes |
| jCard | `.json` | yes | yes |
| xCard | `.xml` | yes | yes |

The format is recognised from the content, not the extension. Unknown vCard properties are kept and written back
unchanged. The formats still to come are listed in [SPECIFICATION.md](SPECIFICATION.md#4-formats).

## Install

**Windows · PowerShell**

```powershell
irm https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases/latest/download/install-windows.ps1 | iex
```

**macOS · Terminal**

```sh
curl -fsSL https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases/latest/download/install-macos.sh | sh
```

**Linux · Terminal**

```sh
curl -fsSL https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases/latest/download/install-linux.sh | sh
```

These commands run a script from the latest release. You can also read and save the script first.
For a specific release, run the saved script with `-Version 0.2.228` in PowerShell or
`--version 0.2.228` with `sh`, substituting the version you want.

Save your work first. Each script checks the download against the release's `SHA256SUMS.txt`,
updates the installed copy and reopens it if it was running. Your settings and address books stay in place.

* Windows asks for administrator rights to install in Program Files. The script removes the SmartScreen
  download mark from the verified program and stops if Smart App Control is on. Portable copies stay separate.
* macOS installs in `/Applications` or, if you can't write there, `~/Applications`. It clears the quarantine flag.
* Linux needs Flatpak. It installs for your account. If the window stays open, close it to finish the update.

## Downloads

Prebuilt files for all three systems are on the [Releases](https://github.com/dunkelherzmann/herbs-contacts-optimizer/releases/latest) page, with `SHA256SUMS.txt` to
check them. They aren't signed by Apple or Microsoft, so each system asks once before opening them, as described
below. Or [build it yourself](#build-from-source). Releases before 0.2.228 were retired
([docs/releases-retired.md](docs/releases-retired.md)).

### macOS

For macOS 15 or later on Apple silicon. Download `Herbs-Contacts-Optimizer-<version>-macOS.zip`, open it, and move
**Herb's Contacts Optimizer** to Applications. It isn't notarized, so macOS refuses to open it at first. Remove the
download flag once:

```sh
sudo xattr -cr "/Applications/Herb's Contacts Optimizer.app"
```

Or try to open the app once, then go to System Settings ▸ Privacy & Security and click **Open Anyway**.

### Linux

A Flatpak for x86_64. Download `Herbs-Contacts-Optimizer-<version>-Linux.flatpak`, then run:

```text
flatpak install --user Herbs-Contacts-Optimizer-<version>-Linux.flatpak
flatpak run org.herbscontactsoptimizer.app
```

This also installs the freedesktop runtime from Flathub if you don't have it yet.

### Windows

For Windows 10 and 11, 64-bit. Download `Herbs-Contacts-Optimizer-<version>-Windows.zip`, extract it anywhere and
open `HerbsContactsOptimizer.exe`. Nothing is installed. If SmartScreen stops it, click **More info**, then
**Run anyway**.

## Build from source

You need Rust (rustup), and nothing else on the Mac. Each system's version is built on that system.

| System | Command | Result |
|---|---|---|
| macOS | `macos/scripts/build.sh` | `dist/Herb's Contacts Optimizer.app` |
| Linux | `linux/scripts/build.sh --install` | Flatpak `org.herbscontactsoptimizer.app` |
| Windows | `powershell -File windows\scripts\build.ps1` | `dist\HerbsContactsOptimizer.exe` |

On Windows the build is one portable file. An app built on your own Mac isn't quarantined, so it opens without a warning. `cargo test --workspace` runs the
tests; the window tests draw the window off screen, so they open nothing. The code is a Cargo workspace: `core/`
holds the contact model, the formats and the clean-up rules, `app/` the window.

## Status

> [!IMPORTANT]
> - **Works today:** opening, cleaning and saving every format above, the Wizard and the Toolbox, editing, Undo
>   and Redo, backups and Keep on Top, on all three systems.
> - **Partly there:** the Google, Outlook and Thunderbird layouts haven't been tried with a real export from
>   those programs yet; the Linux and Windows windows have been checked by tests more than by hand.
> - **Not yet:** the other formats (Windows Contacts, Outlook items, Thunderbird's database, phone backups),
>   typo-tolerant similar names, and screen-reader checks.

Export a backup of your contacts before you use it on real ones. Herb's Contacts Optimizer is a testing app, shared publicly so
others can benefit from it. It is provided as is: no support is promised or given. What has been reported and
what's done is tracked in the open: [bugs.md](bugs.md) and [enhancements.md](enhancements.md).

## Privacy

The app connects to no account and has no network code. It reads only the files you open, writes only the copies you save, and
keeps its settings and backups in its own folder on your computer. Logging is off unless you switch it on.

---

[← All of Herb's apps](https://github.com/dunkelherzmann)

## Credits

The window is drawn with [egui](https://github.com/emilk/egui). Country codes, dialling prefixes and number
ranges come from Google's [libphonenumber](https://github.com/google/libphonenumber) data, and country names from
[Unicode CLDR](https://github.com/unicode-org/cldr-json). The Linux and Windows apps carry the Inter font (SIL OFL
1.1). Each keeps its own licence: see [THIRD-PARTY.md](THIRD-PARTY.md).

MIT licence: use it, change it, share it. See [LICENSE](LICENSE). By dunkelherzmann (github.com/dunkelherzmann).

<p align="center">
  <img src="app/assets/icon-256.png" alt="" width="28"><br>
  <sub>Herb's Contacts Optimizer, one of Herb's apps.</sub>
</p>
