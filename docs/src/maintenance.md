# Generations, cleanup and actions

Three pages of the app maintain the system: **Generations** goes back to an
earlier system, **Cleanup** frees disk space, and **Actions** builds images and
lists recommendations.

## Generations

Every rebuild creates a generation of your system. The **Generations** page
lists them (read from `/nix/var/nix/profiles`), newest first. Each row shows
"Generation …" with its date, NixOS version, kernel and specialisations
("Specialisations: …"). **Refresh** reads the list again. If there are none,
the page says **No system generations found**.

The list is always the one of the machine the app runs on. If you manage another
host, a message says so.

Tags mark three generations:

| Tag                 | Meaning                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------- |
| **running**         | The running system. With a specialisation, the tag names it, for example "running (…)". |
| **default at boot** | The one that starts at the next boot.                                                   |
| **booted**          | The one the machine started with, when that is not the running one.                     |

### Go back to an earlier generation

Each generation that is not running has these buttons (**Boot…** is offered for
every generation that is not the default at boot):

| Button         | What it does                                                                                                                                                                                                |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Compare**    | List what differs from the running system (packages added, removed and changed, and the size). This uses `nvd` when it is installed, otherwise `nix store diff-closures`. The result is in the **Console**. |
| **Test…**      | Run that generation until the next reboot. Asks first.                                                                                                                                                      |
| **Boot…**      | Make it the default from the next boot on, until another generation takes its place. Asks first.                                                                                                             |
| **Switch To…** | Both: run it now and make it the default. A dialog shows the date, version and kernel first. With nh this runs `nh os rollback --to` that generation.                                                       |

To go back to an earlier system:

1. Click **Compare** on the generation to see what would change.
2. Click **Test…** to try it until the next reboot, or **Switch To…**
   and **Switch** to keep it.
3. Enter your password when asked. The command shows no output and only
   reports how it ended. If it fails, the app shows what the command wrote.

> **Warning:** **Test…**, **Boot…** and **Switch To…** change the running system or
> the boot default and ask for your password. To undo, pick the generation you
> came from the same way.

**Test…** and **Boot…** (and **Switch To…** when nh is not installed) go through
the app's privileged helper, so they need the packaged app.

After you activate a system with **Test…**, the page notes that the running
system is not one of the listed generations. The default generation replaces
that system at the next boot.

### When you started an older generation

If a new system does not work, you can restart the machine and pick an older
generation in the boot menu. This only helps once, because the next restart
starts the default generation again. When the app notices this, a message says
"This machine started generation 41, the default is 42.", with the numbers of
your machine.

The message is shown on the **Overview** until you click **Not Now**, and on the
**Generations** page until it is solved. The tray shows one notification
("An older generation was started") and keeps a line in its menu. You are asked
once for each pair of generations.

**Show What Differs** opens a page with the packages, services, firewall ports
and users that the default generation changed, and with the saves that led to
it. It has these buttons:

| Button                        | What it does                                                                                                        |
| ----------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| **Keep Using 41**             | Makes the generation that runs the default at boot. It asks for your password.                                      |
| **Undo the Last Save…**       | Takes back the save that the default generation came from.                                                          |
| **Undo Everything Since 41…** | Takes back every recorded save since the generation that runs. It is offered when there is more than one.           |
| **Compare the Settings…**     | Opens [Compare Commits](applying.md#compare-two-commits) with the commits of both generations, when both are known. |

To undo a save:

1. Click **Undo the Last Save…** and read what would change in your files.
2. Click **Change … Files**. The generation that runs becomes the default at
   boot first, so the next restart is safe. Then `git revert` adds one new
   commit for each undone save. The old commits stay in the history.
3. Click **Test Build** to see whether the system builds, or
   **Rebuild and Switch** to use it.

![What the default generation changed, and the diff of the undo](images/rescue.png)

The undo runs in the **Console**, where git can wait for the passphrase or the
touch that your signing key needs. If a later commit changed the same lines, git
stops, the app aborts the revert and names these commits. No file is changed
then. The undo is also refused when a file of the save has uncommitted changes,
when anything is staged in git, or when a merge or a rebase is not finished.

An undo needs a record of the save, which has some limits:

- DrakeFlake records the saves that it commits itself. A generation from before
  this feature, from a `nixos-rebuild` in a terminal or without automatic commits
  has no record. The page then lists only the commits from that time.
- Without a record, **Restore** on the [History](applying.md#history-and-restoring) page can bring back
  earlier generated settings. Your own files and `flake.lock` stay as they are.
- An undo changes the configuration only. Databases, files in `/var` and files in
  your home stay as the newer system left them.
- If several saves lie between the two generations, undoing only the last one
  gives a system that never ran before. Try it with **Test Build** first.

> **Warning:** Click **Keep Using** before you run a [cleanup](#cleanup). A cleanup
> spares the generation that runs, but only until the next restart.

This is offered on NixOS, when the selected host is this machine. A Mac and
Home Manager on its own have no boot menu for generations.

### Switch to a specialisation

A specialisation is a named variant of the system, see
[Specialisations](options.md#specialisations). If the running generation has
some, its row has the button **Switch Specialisation…**.

1. Click **Switch Specialisation…**.
2. Choose the specialisation in **Switch to:**. "Normal" is the generation
   without one, and "(running)" marks what runs now.
3. Click **Switch** and enter your password.

It lasts until the next reboot, because the default at boot stays the same.
Services that differ restart. The boot menu of NixOS also lists the
specialisations, so you can start one from there.

> **Warning:** This changes the running system. To undo, switch to **Normal** the
> same way, or reboot.

The tray opens the same dialog from its "Specialisation" menu, see
[The tray menu](inputs.md#the-tray-menu).

### Delete a generation

**Delete…** removes one generation, for example a broken one. The running
generation, the booted one and the default at boot have no such button.

> **Warning:** A deleted generation cannot be restored.

The boot menu keeps the entry until the next rebuild. The space is freed by the
next [cleanup](#cleanup). If you clean up first and then pick the old entry in
the boot menu, that system no longer starts.

### Find when a package changed

**Find a Package…** searches all generations by name. Each hit lists the
generations that brought another version, added the package or removed it. Use it
to find the generation with the last good version, then switch to that one or
compare it.

Only packages with a version in their store name are found. What happened before
the oldest generation is not known, so its line says **oldest generation**.

### On a Mac

On a Mac with a nix-darwin host the page works the same way, with the
nix-darwin version instead of the NixOS version. Only **Compare** and
**Switch To…** are offered:

- **Switch To…** runs `darwin-rebuild --switch-generation` after the macOS
  administrator dialog.
- nix-darwin has no Test and no boot entries.

The page is hidden while the selected host is of the other kind (a nix-darwin
host on Linux, a NixOS host on a Mac), because this machine's generations do not
belong to that host.

## Cleanup

The **Cleanup** page shows how much space is free on the disk that holds the
Nix store (**Nix store:**, for example "… free of … (…% used)") and how many
system generations you have (**Generations:**).

![The Cleanup page](images/cleanup.png)

### Free disk space

1. Set **Newest generations to keep:** (1 to 100, 5 when the page opens).
2. Set **Days of recent generations to keep:**. Every generation from that
   many last days stays as well (0 to 365, 7 when the page opens).
3. To leave the dev shells of direnv alone, turn on **Keep dev shells of
   direnv**. nh otherwise removes a shell whose links are older than the days
   above. It has to be downloaded or built again when you enter the folder.
4. To also deduplicate the store, turn on **Also deduplicate the store (slow,
   saves space)**.
5. Read **Preview:**. It counts what goes and follows the numbers above.
6. Click **Clean Up…**. A dialog lists every generation, dev shell and build
   result that goes. Nothing is deleted yet.
7. Click **Clean Up…** in the dialog. The window switches to the **Console**.
8. nh lists what it will delete, with the profiles of other users, and asks once
   more. Click **Yes** to delete or **No** to stop.

This runs `nh clean all`. It removes older generations of every profile, `result`
links of `nix build` and dev shells, then everything in the store that nothing
uses any more. Old boot menu entries disappear with the next rebuild.

The running generation and the booted one always stay. nh can only keep the
newest ones, so if one of the two is older than your numbers, every generation
from it on stays too. The dialog says how many that are.

The previewed size is an upper limit. Files that a deduplicated store shares
with a path that stays do not free any space.

> **Warning:** Removed generations cannot be restored. You can no longer boot
> or switch to them. Check the numbers before you click **Yes**.

Differences by setup:

- Without nh, the app runs `nix-env --delete-generations` for the system profile
  as root and for your own profiles (Home Manager and `nix profile`) as you. It
  then runs `nix-collect-garbage`. Dev shells, `result` links and the profiles of
  other users stay, and the store is not deduplicated. The **Clean Up** button of
  the dialog is the only question.
- Without nh and without a way to get root (`pkexec`, `run0` or `sudo`),
  cleanup cannot run and the console says so.
- On a Mac, nh cannot ask its question in the console. The macOS administrator
  dialog is the only confirmation.

### See what keeps space in use

Nix never deletes a store path that something still needs. **What Keeps Space in
Use** lists what that is, the largest first: generations, dev shells, build
results, running programs and other links. The size is what only that entry
keeps. **shared** means that something else needs all of it too. The list is read
when the page opens, which takes a few seconds on a large store.

| Button                     | What it does                                                                                                       |
| -------------------------- | ------------------------------------------------------------------------------------------------------------------ |
| **Keep in every cleanup**  | The app links the store paths itself, so no cleanup removes them, even when the `result` link or the shell is gone |
| **Let cleanups remove it** | Remove the link of the app                                                                                         |
| **Remove…**                | Remove the links of a dev shell or a `result` link. The next cleanup frees the space, your files stay              |

A dev shell you keep stays as it is now. When its flake changes, direnv makes a
new one that is not kept. **Keep dev shells of direnv** covers those as well.

Generations go with a cleanup. Links of other programs (for example rustup or
pre-commit) are only shown, because those programs break without them.

### Remove tried packages

**Remove Tried Packages (…)** forgets the packages you started with **Try It**
on the [Packages](packages.md) page. The number shows how many there are. The
page then switches to the **Console**, which says how many were removed. The next cleanup frees their space.

## Actions

The **Actions** page holds recommendations and one-off tasks. Problems with the
disks of this computer come first under **Your Hardware**.

![The Actions page with image building and recommendations](images/actions.png)

### Recommendations

After the current values of your configuration are evaluated, the app suggests
settings that your configuration does not have. Until then the section says
"Recommendations appear once the current values are evaluated." Examples:

- installing nh, unless it is installed as a package,
- deduplicating the Nix store automatically (for a nix-darwin host on a
  schedule with `nix.optimise.automatic`, because nix-darwin refuses
  `nix.settings.auto-optimise-store`),
- cleaning up old generations automatically (nh's cleaner, or
  `nix.gc.automatic` where there is no nh module, as on nix-darwin),
- turning on the NixOS manual,
- fixing option documentation that fails to evaluate,
- removing old generations when many are kept,
- turning on direnv, which loads [dev shells](dev-shells.md) when you enter a
  folder,
- updating nixpkgs when it is old.

On a host with `nix.enable = false`, the app does not suggest
`nix.optimise.automatic` or `nix.gc.automatic`, because both require it.

Each suggestion has one button:

| Button                | What it does                                                                                  |
| --------------------- | --------------------------------------------------------------------------------------------- |
| **Stage this change** | Stages the setting and opens the Changes page. [Apply it](applying.md) like any other change. |
| **Open**              | Goes to the page that handles it.                                                             |
| **Show them**         | Opens the first option concerned on the Options page.                                         |

If a setting cannot be staged, **Stage this change** stays on the Actions page
and shows an error above the suggestions with the option name and the reason.
Settings of the same suggestion that could be staged stay staged.

When there is nothing to suggest, the page says "Nothing to recommend: your
configuration already does all of this."

### Your Hardware

On the machine you are using, the app compares the hardware with the evaluated
values of your configuration. It lists what it found, the settings that are
missing and what is already set up.

![What the app found on a ThinkPad T480](images/hardware.png)

Each proposal names the option it sets. **Stage** adds the setting to the
Changes page, limited to this host, where you review and
[apply](applying.md) it like any other change. If a setting is turned on by a
module, by nixos-hardware or in your own files, it is not proposed again.

| Proposal                                         | Condition                                                                                                 |
| ------------------------------------------------ | --------------------------------------------------------------------------------------------------------- |
| Microcode of the processor                       | An AMD or Intel processor, and `updateMicrocode` is off.                                                  |
| `hardware.enableRedistributableFirmware`         | It and `hardware.enableAllFirmware` are off.                                                              |
| `hardware.graphics.enable`                       | There is a graphics chip, and the configuration starts a login screen (`services.displayManager.enable`). |
| [NVIDIA driver](#nvidia-graphics)                | There is an NVIDIA chip, and `services.xserver.videoDrivers` has no `nvidia`.                             |
| `hardware.bluetooth.enable`                      | There is a Bluetooth adapter.                                                                             |
| `services.fprintd.enable`                        | The fingerprint reader is in the list of supported readers in your nixpkgs.                               |
| `services.power-profiles-daemon.enable`          | There is a battery, and TLP, auto-cpufreq and tuned are off.                                              |
| `services.fstrim.enable`                         | A disk supports trim, and your configuration turned the weekly trim off. It is on by default.             |
| `services.fwupd.enable`                          | The computer started with UEFI.                                                                           |
| `kvm-intel` or `kvm-amd` in `boot.kernelModules` | The processor can run virtual machines, libvirtd is on, and the module is missing.                        |

An option that your nixpkgs does not have is not proposed. In a virtual machine
the section leaves out microcode, firmware, fwupd and power management, because
its host takes care of them.

The section is hidden when the selected host is not this machine, for a
standalone Home Manager configuration and on nix-darwin.

#### What does not match

Below the proposals, the app names what differs between this computer and the
configuration:

- a disk in `fileSystems` or `swapDevices` that does not exist, for example
  because it was formatted again and has a new UUID,
- a mounted disk or a swap in use that is not in the configuration,
- a storage or USB module that `nixos-generate-config` would add to
  `boot.initrd.availableKernelModules`,
- a network, graphics, sound or Bluetooth device without a driver.

> **Warning:** If a disk in `fileSystems` does not exist, the next start can stop
> in the emergency shell. Correct the entry before you restart. If you already
> restarted, select an older generation in the boot menu.

The app does not change `hardware-configuration.nix`. Edit the file yourself, or
run `nixos-generate-config --show-hardware-config` to see what NixOS would write
for this computer.

Disks that are named by `/dev/disk/by-id` or `/dev/disk/by-path` are not
checked, because those names can hold serial numbers. Disks with the `nofail` or
`noauto` option may be missing, and removable disks are left out.

#### NVIDIA graphics

The app names the chip but does not know its generation, and the right settings
depend on that. The recipe **Set up my NVIDIA graphics card** asks for it, see
[Recipes](recipes.md#graphics-cards-from-nvidia). These are the settings:

- `services.xserver.videoDrivers = [ "nvidia" ];` turns on the driver of NVIDIA,
  also on Wayland.
- `hardware.nvidia.open` chooses the open kernel modules. They need a chip of the
  Turing generation (GTX 16 or RTX 20) or newer. For an older chip, set it to
  `false`.
- An old chip needs an older driver, which `hardware.nvidia.package` selects.
- In a laptop with a second chip, `hardware.nvidia.prime` needs the bus ID of
  both. With two chips, the app shows them under **Graphics:** as the option
  takes them, for example `PCI:1:0:0`.

The driver is not free software, so nixpkgs only builds it when unfree packages
are allowed. See the
[NVIDIA page of the NixOS Wiki](https://wiki.nixos.org/wiki/NVIDIA) for the
generations and the matching drivers.

#### A module for your model

[nixos-hardware](https://github.com/NixOS/nixos-hardware) is a collection of
NixOS modules with fixes and settings for single laptop and board models.

1. Click **Find Modules**. The app downloads the newest nixos-hardware and
   compares its modules with your model. The model is not sent anywhere.
2. Read the names. Several can fit, for example one with and one without an
   NVIDIA card. Pick the one for your model.
3. Click **Stage** and [apply](applying.md) the change.

A module is only offered when its name fits the model. Otherwise the section
offers the module for your processor (`common-cpu-…`), which only turns on
microcode updates. A model with an unusual name may be missed although a module
exists. The [list of nixos-hardware](https://github.com/NixOS/nixos-hardware#list-of-profiles)
has all of them.

The generated file imports the module. If several systems import that file, the
module applies to all of them. To update or remove it, see
[Packages pinned by DrakeFlake](inputs.md#packages-pinned-by-drakeflake).

The module part is hidden in a virtual machine, and when nixos-hardware is an
input of your flake or a module was added here already.

### Create images

You can build your system as an image: a live or installer ISO, a VM disk, an
SD card image, a container or a cloud image.

The formats offered depend on the host's nixpkgs. The app asks the chosen
host's NixOS for its built-in image builder (`system.build.images`) and lists
what it has. That builder needs NixOS 25.05 or newer. On an older NixOS the
section says "This NixOS has no image builder (system.build.images needs NixOS
25.05 or newer)."

The app shows each format as its name with the builder's name in brackets, for
example "Live ISO (iso)". A format the app has no name for shows the builder's
name alone.

The image leaves out what belongs to the disks of the host: its `fileSystems`,
swap, LUKS devices and boot loader. Each format brings its own. Without this, an
image would wait at the start for disks that are not there.

| Format                     | Builder name         | What you get                                               |
| -------------------------- | -------------------- | ---------------------------------------------------------- |
| **Live ISO**               | `iso`                | A bootable live ISO.                                       |
| **Installer ISO**          | `iso-installer`      | A bootable NixOS installer ISO.                            |
| **QEMU disk**              | `qemu`               | A disk image for QEMU.                                     |
| **QEMU disk (UEFI)**       | `qemu-efi`           | A QEMU disk image that boots with UEFI.                    |
| **Raw disk**               | `raw`                | A raw disk image.                                          |
| **Raw disk (UEFI)**        | `raw-efi`            | A raw disk image that boots with UEFI.                     |
| **SD card**                | `sd-card`            | An SD card image, for example for single-board computers.  |
| **VirtualBox**             | `virtualbox`         | A VirtualBox VM image.                                     |
| **VMware**                 | `vmware`             | A VMware VM image.                                         |
| **Hyper-V**                | `hyperv`             | A Hyper-V VM image.                                        |
| **Proxmox VM**             | `proxmox`            | A Proxmox VM image.                                        |
| **Proxmox container**      | `proxmox-lxc`        | A Proxmox LXC container.                                   |
| **LXC container**          | `lxc`                | An LXC container.                                          |
| **LXC container metadata** | `lxc-metadata`       | The metadata file that goes with an LXC container.         |
| **KubeVirt VM**            | `kubevirt`           | A disk image for KubeVirt on Kubernetes.                   |
| **kexec bundle**           | `kexec`              | A bundle that boots NixOS from a running Linux with kexec. |
| **Oracle Cloud**           | `oci`                | An Oracle Cloud image.                                     |
| **Amazon EC2**             | `amazon`             | An Amazon EC2 image.                                       |
| **Azure**                  | `azure`              | A Microsoft Azure image.                                   |
| **Google Compute Engine**  | `google-compute`     | A Google Compute Engine image.                             |
| **DigitalOcean**           | `digital-ocean`      | A DigitalOcean image.                                      |
| **Linode**                 | `linode`             | A Linode image.                                            |
| **OpenStack**              | `openstack`          | An OpenStack image.                                        |
| **OpenStack (ZFS)**        | `openstack-zfs`      | An OpenStack image with ZFS.                               |
| **Apache CloudStack**      | `cloudstack`         | An Apache CloudStack image.                                |
| **Vagrant (VirtualBox)**   | `vagrant-virtualbox` | A Vagrant box for VirtualBox.                              |

Images are NixOS-only. The section is only shown for a NixOS host on a NixOS
machine.

1. Choose the system and the format. The system list holds this host ("… (this
   system)") and the other NixOS hosts of your flake. It only shows when your
   flake has more than one. Type in **Filter system** or **Filter format**
   to narrow a long list.
2. Click **Build Image**. Building can take a long time. The progress is in the
   **Console**.
3. When it is done, the page shows "… image ready: …" with:
   - **Save As…**: copy the image somewhere,
   - **Show in Folder**: open the folder that holds it,
   - **Start in VM**: boot it in QEMU (for ISO, QEMU and raw disk images). The
     image itself is not changed.

If QEMU stops in the first seconds, the **Console** shows its output and says
why the image could not start.

### Try in a VM

**Build and Start** builds a system of your flake and starts it in QEMU, as it
is saved now. Choose another NixOS host first if the flake has more than one.
To try staged changes, choose **Try in a VM** under **Review and Apply…** on the
[Changes](applying.md#try-changes-in-a-vm) page.

The VM reads the Nix store of this machine, so it builds much faster than an
image and needs little space. If it stops in the first seconds, the **Console**
shows its output and the run counts as failed.

- Its disk is empty at every start. Files from the last try are gone.
- It has none of your files, passwords or secrets. A user without a password in
  the configuration cannot log in, and a service that needs a secret fails.
- It gets 4 GiB of memory and 2 cores, unless your configuration sets other
  values.

Settings for the VM alone go into `virtualisation.vmVariant`. This one lets a
user log in and gives the VM 8 GiB:

```nix
virtualisation.vmVariant = {
  users.users.alice.initialPassword = "test";
  virtualisation.memorySize = 8192;
};
```

A user with `hashedPasswordFile` also needs
`users.users.alice.hashedPasswordFile = lib.mkForce null;` in there.

If the configuration turns off `virtualisation.graphics`, the VM opens in a
terminal instead of a window. Without `/dev/kvm` it still starts, but it is
very slow.

## Related

- [Reviewing and applying](applying.md)
- [Packages](packages.md)
- [nix-darwin systems](darwin.md)
- [Troubleshooting](troubleshooting.md)
