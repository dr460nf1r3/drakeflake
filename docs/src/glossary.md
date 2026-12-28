# Glossary

What the words in the app and in this guide mean. In the app, a small question
mark behind a word shows the same text. To hide the question marks, turn off
**Explain terms** in the [settings](settings.md#appearance).

## Activation

The step that makes a new system the running one. It updates the files in /etc,
creates users and restarts services.

**nix-darwin:** The step that makes a new system the running one. It updates the
files in /etc, applies the macOS settings and restarts services.

**A standalone home:** The step that puts a new home into use. It links the
files into your home folder and restarts your user services.

See [What happens when you apply](applying.md#what-happens-when-you-apply).

## Area

The first part of an option name, for example services in
services.openssh.enable. DrakeFlake can write one generated file per area.

See [Generated files](settings.md#generated-files).

## Binary cache

A server with finished builds. Nix downloads a package from there instead of
building it, and a signature shows that the package was not changed.

See [Binary caches](binary-caches.md).

## Build

Nix makes a package or a whole system from its sources. The result goes into the
Nix store. The running system stays as it is.

See [Applying](applying.md#applying).

## Closure

A store path together with everything it needs to run. The closure of your
system is all that has to be on the disk for it.

See [Installed](installed.md).

## Customised package

A package that is built with other features, patches or flags than nixpkgs uses.
No binary cache has it, so your machine builds it.

See [Customise a package](packages.md#customise-a-package).

## CVE

The public number of a known security problem, for example CVE-2024-3094. A
package can be listed with a CVE although your use of it is not affected.

See [Read the result](vulnerabilities.md#read-the-result).

## Derivation

The exact instructions for one build: the sources, the tools and the steps. Nix
writes them to a .drv file before it builds.

## Entry

An item that you name yourself inside of an option, for example a user in
users.users or a site in services.nginx.virtualHosts.

See [Named entries](options.md#named-entries).

## Evaluation

Nix reads your flake and works out the value of each option and what has to be
built. Your running system does not change in this step.

## Exception

Your permission for a package that nixpkgs refuses to build otherwise, because
it is unfree or insecure.

See [Allow unfree, insecure and broken
packages](packages.md#allow-unfree-insecure-and-broken-packages).

## Flake

A folder with a file flake.nix. It says which sources your system is built from
and what comes out of them.

See [What it changes](introduction.md#what-it-changes).

## Follows

Makes an input use one of your own inputs instead of a second copy. This saves
downloads and disk space.

See [Inputs of inputs](inputs.md#inputs-of-inputs).

## Garbage collection

Deletes everything in the Nix store that nothing uses any more. What an existing
generation needs stays, so old generations have to go first.

See [Cleanup](maintenance.md#cleanup).

## Generated file

A .nix file that DrakeFlake writes and overwrites. The configuration of your
host imports it once.

See [Generated files](settings.md#generated-files).

## Generation

One saved version of your system. Each rebuild with a change that stays after a
restart makes a new one, and you can start an older one again.

**nix-darwin:** One saved version of your nix-darwin system. Each rebuild with a
change makes a new one, and you can switch back to an older one.

**A standalone home:** One saved version of your home. Each switch to a changed
home makes a new one, and you can switch back to an older one.

See [Generations](maintenance.md#generations).

## Hive

The part of a flake that describes several computers for the program colmena, so
that they can be updated together.

See [Fleet](fleet.md).

## Home Manager

Sets up the programs and files of one user, in the way NixOS sets up the whole
system.

See [Home Manager](home-manager.md).

## Host

The configuration of one computer in your flake. It has a name in
nixosConfigurations.

**nix-darwin:** The configuration of one Mac in your flake. It has a name in
darwinConfigurations.

**A standalone home:** The configuration of one home in your flake. It has a
name in homeConfigurations, for example alice@laptop.

See [Choose the host](setup.md#choose-the-host).

## Impact

What the staged changes would do to the running system: other packages,
restarted services and the disk space they take.

See [Check the impact](applying.md#check-the-impact).

## Impermanence

The root file system is emptied at every boot. Only the files and folders that
you list are kept.

See [Impermanence](impermanence.md).

## Input

A source that your flake uses, for example nixpkgs. Its exact version is written
in the lock file.

See [Flake inputs](inputs.md).

## Insecure

nixpkgs marks a package as insecure when it has known security problems that are
not fixed in this version. It is only built after you allow it.

See [Insecure packages](packages.md#insecure-packages).

## Lock file

The file flake.lock. It holds the exact version of every input, so a rebuild
gives the same result until you update.

See [Flake inputs](inputs.md).

## Managed

Set by DrakeFlake in its generated file. You can hand the setting back to your
own files at any time.

See [Hand a setting back to your
configuration](applying.md#hand-a-setting-back-to-your-configuration).

## Module

A .nix file that adds options, gives them values or does both. Your
configuration is made of many modules.

See [Add an input](inputs.md#add-an-input).

## Nix store

The folder /nix/store. Nix keeps all packages and systems there, and nothing in
it is changed after it was built.

See [Cleanup](maintenance.md#cleanup).

## nix-darwin

Sets up a Mac with Nix modules, in the way NixOS sets up a Linux system.

See [nix-darwin systems](darwin.md).

## nixpkgs

The collection of packages and NixOS modules that most flakes use as an input.

See [Packages](packages.md).

## Node

One computer of a hive. DrakeFlake reaches it over SSH.

See [The node list](fleet.md#the-node-list).

## Option

One setting with a name, for example services.openssh.enable. A module defines
the option, and your configuration gives it a value.

See [Searching and changing options](options.md).

## Option type

Says which values an option takes, for example true or false, a number or a list
of packages. Nix refuses a value of another type.

See [Type checks](options.md#type-checks).

## Overlay

A change to nixpkgs that adds or replaces packages. Everything that uses a
replaced package is built again with the new one.

See [Only this package or
everywhere](packages.md#only-this-package-or-everywhere).

## Own file

A .nix file that you wrote yourself. DrakeFlake changes it only when you ask for
it and shows the difference first.

See [Change a setting in your own
file](options.md#change-a-setting-in-your-own-file).

## Pinned package

A package from a fixed version of another nixpkgs. An update of your inputs does
not change it.

See [Take a package from another
channel](packages.md#take-a-package-from-another-channel).

## Priority

Decides which value wins when several files set the same option. For lists and
sets it also decides whether the values are added together.

See [Priority](options.md#priority).

## Recipient

A public key that a file with secrets is encrypted for. Whoever has the matching
private key can read the file.

See [Read the details](secrets.md#read-the-details).

## Save only

DrakeFlake writes the generated files and stops there. The running system does
not change until the next rebuild.

See [Applying](applying.md#applying).

## sops

A program that encrypts the values in a file, so that passwords and keys can be
stored in your flake. DrakeFlake never decrypts such a file.

See [Secrets](secrets.md).

## Specialisation

A named variant of your NixOS system with extra settings, for example for
gaming. You can switch to it without a rebuild.

See [Specialisations](options.md#specialisations).

## Staged

Chosen in the app, but not written to a file yet.

See [Check your staged changes](applying.md#check-your-staged-changes).

## Standalone home

Home Manager without NixOS or nix-darwin. A switch changes only the programs and
files of one user and needs no password.

See [Home Manager on its own](home-manager.md#home-manager-on-its-own).

## State version

The release that a system or home was first installed with. Programs use it to
keep the format of old data. It is not the version you run, so do not raise it
for an update.

## Store path

One file or folder in the Nix store. A code in its name depends on how it was
built, so several versions can exist next to each other.

See [Installed](installed.md).

## Target

A flake, a host and an output file, saved under one name. All pages show the
target that is loaded.

See [Targets](targets.md).

## Unfree

The licence of the package restricts its use, changes or copies. nixpkgs only
builds it after you allow it.

See [Unfree packages](packages.md#unfree-packages).

## Related

- [Introduction](introduction.md)
- [Frequently asked questions](faq.md)
- [Settings](settings.md)
