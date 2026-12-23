# Changelog

<img src="docs/src/images/drakeflake.svg" width="96" alt="DrakeFlake icon">

All notable changes to DrakeFlake.

## [1.1.0] - 2026-12-23

### Bug fixes

- _(selftest)_ Read the commit result from the system model
- _(qml)_ Review and fix the interface
- _(qml)_ Second review pass over the interface
- _(flake)_ Read the content hash under Determinate Nix with lazy trees
- _(qml)_ Rename the scroll view id that fails the lint on macOS
- _(qml)_ Stop the refresh loop and read installed code themes
- _(qml)_ Align the new pages with the rest of the app
- _(darwin)_ Satisfy clippy in the tray and the file chooser
- Check for upgrades on macOS and restore the icons of fleet rows
- _(console)_ Keep the whole output and follow its newest line
- _(ui)_ Make room for shortcuts in menus and fit the target button
- _(console)_ Keep following a short output when the header changes
- _(fleet)_ Center the loading message and wait for the hive search
- _(ui)_ Keep the sidebar still when an entry is clicked

### Documentation

- _(fleet)_ Add screenshots

### Features

- _(fleet)_ Manage a colmena hive on a Fleet page
- _(pulls)_ Follow pull requests until they run on your system
- _(installed)_ Show what the system consists of and why
- _(actions)_ Try a system in a VM before applying it
- _(inputs)_ Preview what an update brings
- _(vulnerabilities)_ List packages with known CVEs
- _(changes)_ Apply with a safety timer that goes back
- _(upgrade)_ Find renamed and removed options before an update
- _(secrets)_ Edit sops files and show what uses them
- _(ui)_ Make the pages, dialogs and wording consistent
- _(ui)_ Consistent dropdowns, calmer focus and three more cards
- _(targets)_ Keep several flakes and switch between them
- _(upgrade)_ List new options next to the ones in use
- _(tray)_ Open findings and pages in the running window
- _(tray)_ Report changed systems and old generations
- _(tray)_ Check for vulnerabilities and outdated settings daily

### Performance

- Reload faster after a change to the flake

### Refactoring

- Review and fix all crates
- Second review pass over all crates

### Tests

- _(vm)_ Give the safety timer step its helper
- _(darwin)_ Run the QML tests with the style of the app
- _(darwin)_ Skip names APFS refuses and ignore the host name call
- _(ui)_ Keep the clicked sidebar entries in view with any font
- _(selftest)_ Accept an empty console without a second generation
- _(nix)_ Give the Rust tests their own nix store

## [1.0.0] - 2026-10-24

### Bug fixes

- Selftest expectation and rate-limited magic cache
- _(blur)_ Never drop the Wayland effects at exit

### Features

- Initial release on GitHub
