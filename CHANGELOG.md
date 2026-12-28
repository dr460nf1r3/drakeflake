# Changelog

<img src="docs/src/images/drakeflake.svg" width="96" alt="DrakeFlake icon">

All notable changes to DrakeFlake.

## [1.4.0] - 2026-12-28

### Bug fixes

- _(overview)_ The note of the Upgrade Assistant tile fits on one line
- _(inputs)_ The spinner of an input is level with its buttons
- _(docs)_ A clicked chapter is filled like an entry of the sidebar
- _(fleet)_ The details of a node list every value again
- _(tour)_ The bar is centered under the pages
- _(checkup)_ Fix is on the right of a finding
- _(ui)_ A button has the same space on both sides of its label

### Documentation

- New screenshots

### Features

- _(overview)_ Twelve tiles, the sections with data first
- _(fleet)_ Commits and failed units of a node stand side by side
- _(setup)_ The assistant is centered and as wide as the overview

## [1.3.0] - 2026-12-28

### Bug fixes

- _(actions)_ A system starts in a VM again, and the Console no longer says it was turned off
- _(actions)_ Images start without the disks of the host, and a VM that fails at once says why
- _(apply)_ A stopped, undone or pending apply says so on every page
- _(fleet)_ A deploy that went back keeps the earlier roll back record
- _(packages)_ The empty Apps list leads to All Packages, and the tabs of the details stay in place
- _(options)_ The tree has a count, descriptions and its entries, and stays in Home Manager
- _(caches)_ The way back leads to the page that opened them
- _(secrets)_ A host without sops-nix can add it from the page
- _(actions)_ Nh as a package counts as installed
- _(cleanup)_ The running and the booted generation stay
- _(setup)_ The import line stays visible after the import was found
- _(search)_ Lists sort without regard to case, and well-known packages come first
- _(functions)_ A definition stands behind its term
- _(console)_ Harmless lines are not red, rows have one height, and unreadable defaults are not counted
- _(explain)_ A conflict names the line in nixpkgs files too
- _(history)_ Compare on an entry starts the comparison
- _(ui)_ The question bar keeps the current sidebar entry in view, and only that one is marked
- _(ui)_ Lists have the view colour, searches start empty and focused, and pages do not jump
- _(generations)_ Booting an older generation makes no copy of it
- _(fleet)_ An install through a forwarded port ends, and a new node is not shown offline
- _(secrets)_ The automatic commit holds a new secret file
- _(console)_ The Console follows a new run, and a download is one line
- _(customise)_ Arguments are explained and shown with their value
- _(ui)_ Labels, check boxes and message icons line up with their text
- _(ui)_ Texts name the user, the type and the system that is loading
- _(actions)_ Only image formats that start are offered, and a failed build is shown on the page
- _(ui)_ Labels stand on the first line of fields with several lines
- _(fleet)_ A deploy that fails before the activation keeps the earlier roll back record
- _(secrets)_ A file added to git is part of the next commit also after a restart
- _(images)_ An image format of the user keeps its own boot loader and encrypted disks
- _(cleanup)_ An old copy of the running generation no longer keeps all others
- _(customise)_ A package name with a version has the replacements of the plain one
- _(fleet)_ A failed key upload and an early cancel keep the earlier roll back record
- _(apply)_ Keep always reaches the safety timer, and a stopped run keeps its state and its reason
- _(ui)_ Messages, focus and searches that the reviews found wrong
- _(console)_ The view follows again after an explained error
- _(console)_ Errors of the app are red, and the progress line says what is built
- _(generations)_ A refused action no longer shows the result of the run before
- _(changes)_ A newer generation is offered only when there is one
- _(fleet)_ A roll back clears the failed deploy of its node
- _(inputs)_ An input without a date has no age
- _(images)_ The Actions page says when an image did not start
- _(ui)_ The first sidebar entry is not hidden under the fade
- _(secrets)_ A secret without an owner is shown as one of root
- _(helper)_ The way back is reported once
- _(package)_ The Rust toolchain is no runtime dependency
- _(ui)_ The selected host is not called this system
- _(ui)_ No gap under the running generation, and History breaks between words
- _(ui)_ Nothing moves when a value arrives, also with other fonts
- _(apply)_ A refused password is no failed run
- _(services)_ A refused password blames no service
- _(apply)_ A rebuild commits what an earlier apply saved
- _(checkup)_ A reload or a new system repeats the check
- _(checkup)_ A lint about several places is one entry
- _(checkup)_ A package twice in a file keeps its fix
- _(vulnerabilities)_ A scan goes on when another target loads
- _(upgrade)_ The result shows only for the inputs it was made with
- _(apply)_ Ask Again and Switch To show the password dialog of the app
- _(apply)_ The Console does not call a system for the next boot activated
- _(changes)_ A refused try is offered again the way it was chosen
- _(ui)_ The status bar says that the password is awaited
- _(settings)_ The button shows that the tray runs
- _(ui)_ A rebuild until the reboot is not said to create a generation
- _(ui)_ Option names break after a dot, not inside a word
- _(changes)_ A staged removal is not offered a second time

### Documentation

- _(checkup)_ Statix does not report == true
- The check box of the tray has its name from the app
- _(apply)_ The questions before this machine becomes another host

### Features

- _(apply)_ The app asks before this machine becomes another host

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
