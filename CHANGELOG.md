# Changelog

<img src="docs/src/images/drakeflake.svg" width="96" alt="DrakeFlake icon">

All notable changes to DrakeFlake.

## [1.2.0] - 2026-12-27

### Bug fixes

- _(ui)_ Drop the highlight when a search replaces the picked row
- _(tray)_ Give every menu entry an icon
- Correct what a review of the whole app found
- _(selftest)_ Give the fixture scripts a shebang
- _(helper)_ Refuse folders of root that a group can write to
- End cancelled requests and forget data of the old flake
- _(ci)_ Format all files, complete the fleet fake, run the standalone suite
- Open lists at their top, explain an unsaved running system, repair two checks
- Tighter app tiles, apps open with the packages section
- _(ci)_ The unit tests of a switch pass on macOS
- Findings of the test drive
- One set of text conventions, enforced by lint
- _(ui)_ Entries under the fade of the sidebar open on a click
- _(ui)_ A failed apply, unsaved states and module values say what is true
- _(ui)_ Less to look at on Fleet, Settings, Customise, Actions, Inputs and Overview
- _(ui)_ The same words, icons and edges on every page, and a tree for Home Manager
- _(ui)_ The recorded capabilities do not depend on an installed nh

### Documentation

- Renew the screenshots of the guide
- Show the new pages in the guide
- _(agents)_ Name the new crates and models
- New screenshots

### Features

- _(fleet)_ Check space, units and containers before a deploy
- _(fleet)_ Deploy in waves and with a safety timer on each node
- _(fleet)_ Show which commits a node misses and if they matter
- _(fleet)_ Collect garbage and restart nodes in groups
- _(cleanup)_ Show what keeps the store in use and preview a cleanup
- _(history)_ Compare the options of two commits
- _(checkup)_ Find leftovers in the flake and fix them
- _(inputs)_ Guide an update from the preview to the commit
- Search packages over generations, delete one and tidy up packages
- _(installed)_ Show what this machine compiled and how long it took
- _(packages)_ Browse apps with names, icons and categories
- _(history)_ Fetch and pull the flake from its git remote
- _(packages)_ Take packages from pull requests and channels
- _(options)_ Keep settings in specialisations
- _(settings)_ Split the page into tabs and fix finds of a VM run
- Edit entries, own files, inputs, caches, secrets and packages, check the impact and search from KRunner
- Edit, remove and adopt settings in your own files
- Error explanations, glossary hovers and the own app index
- Hardware check on the Actions page
- Recipes for Steam, battery life and Flathub
- Service view with status, logs and the options behind a unit
- First-run tour
- Theme icons in the app list
- Dependency tree of a system
- Version and source of a customised package
- Rescue mode after starting an older generation
- Apps and all packages as two views of one page
- Option search by intent
- Dev shells
- Recipes as search hits and from the hardware check
- Package details with about, customise and why here
- Apps as cards
- Recipes for every goal of the wiki survey
- _(ui)_ One review page to apply, staging keeps the page and searches read more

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

## [1.0.0] - 2026-10-24

### Bug fixes

- Selftest expectation and rate-limited magic cache
- _(blur)_ Never drop the Wayland effects at exit

### Features

- Initial release on GitHub
