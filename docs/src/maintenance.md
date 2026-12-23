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

Tags mark three generations:

| Tag                 | Meaning                                                                                 |
| ------------------- | --------------------------------------------------------------------------------------- |
| **running**         | The running system. With a specialisation, the tag names it, for example "running (…)". |
| **default at boot** | The one that starts at the next boot.                                                   |
| **booted**          | The one the machine started with, when that is not the running one.                     |

### Go back to an earlier generation

Each generation that is not running has these buttons (**Boot** is offered for
every generation that is not the default at boot):

| Button         | What it does                                                                                                                                                                                                |
| -------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Compare**    | List what differs from the running system (packages added, removed and changed, and the size). This uses `nvd` when it is installed, otherwise `nix store diff-closures`. The result is in the **Console**. |
| **Test**       | Run that generation until the next reboot.                                                                                                                                                                  |
| **Boot**       | Make it the default from the next boot on.                                                                                                                                                                  |
| **Switch To…** | Both: run it now and make it the default. A dialog shows the date, version and kernel first. With nh this runs `nh os rollback --to` that generation.                                                       |

To go back to an earlier system:

1. Click **Compare** on the generation to see what would change.
2. Click **Test** to try it until the next reboot, or **Switch To…**
   and **Switch** to keep it.
3. Enter your password when asked. The command shows no output and only
   reports how it ended. If it fails, the app shows what the command wrote.

> **Warning:** **Test**, **Boot** and **Switch** change the running system or
> the boot default and ask for your password. To undo, pick the generation you
> came from the same way.

**Test** and **Boot** (and **Switch To…** when nh is not installed) go through
the app's privileged helper, so they need the packaged app.

After you activate a system with **Test**, the page notes that the running
system is not one of the listed generations. The default generation replaces
that system at the next boot.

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
3. To also deduplicate the store, turn on **Also deduplicate the store (slow,
   saves space)**.
4. Click **Clean Up…**. The window switches to the **Console**.
5. nh lists what it will delete and asks first. Click **Yes** to delete or
   **No** to stop.

This runs `nh clean all`. It removes older generations, then everything in the
store that nothing uses any more. Old boot menu entries disappear with the next
rebuild.

> **Warning:** Removed generations cannot be restored. You can no longer boot
> or switch to them. Check the numbers before you click **Yes**.

Differences by setup:

- Without nh, the app deletes the old system generations as root with
  `nix-env --delete-generations`, keeping the newest ones and the recent ones
  like nh does. It then runs `nix-collect-garbage`. User and Home Manager
  profiles are left alone, the store is not deduplicated, and there is no
  **Yes**/**No** question.
- Without nh and without a way to get root (`pkexec`, `run0` or `sudo`),
  cleanup cannot run and the console says so.
- On a Mac, nh cannot ask its question in the console. The macOS administrator
  dialog is the only confirmation.

### Remove tried packages

**Remove Tried Packages (…)** forgets the packages you started with **Try It**
on the [Packages](packages.md) page. The number shows how many there are. The
page then switches to the **Console**, which says how many were removed. The next cleanup frees their space.

## Actions

The **Actions** page holds one-off tasks and recommendations.

![The Actions page with image building and recommendations](images/actions.png)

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

| Format                    | Builder name         | What you get                                               |
| ------------------------- | -------------------- | ---------------------------------------------------------- |
| **Live ISO**              | `iso`                | A bootable live ISO.                                       |
| **Installer ISO**         | `iso-installer`      | A bootable NixOS installer ISO.                            |
| **QEMU disk**             | `qemu`               | A disk image for QEMU.                                     |
| **QEMU disk (UEFI)**      | `qemu-efi`           | A QEMU disk image that boots with UEFI.                    |
| **Raw disk**              | `raw`                | A raw disk image.                                          |
| **Raw disk (UEFI)**       | `raw-efi`            | A raw disk image that boots with UEFI.                     |
| **SD card**               | `sd-card`            | An SD card image, for example for single-board computers.  |
| **VirtualBox**            | `virtualbox`         | A VirtualBox VM image.                                     |
| **VMware**                | `vmware`             | A VMware VM image.                                         |
| **Hyper-V**               | `hyperv`             | A Hyper-V VM image.                                        |
| **Proxmox VM**            | `proxmox`            | A Proxmox VM image.                                        |
| **Proxmox container**     | `proxmox-lxc`        | A Proxmox LXC container.                                   |
| **LXC container**         | `lxc`                | An LXC container.                                          |
| **kexec bundle**          | `kexec`              | A bundle that boots NixOS from a running Linux with kexec. |
| **Oracle Cloud**          | `oci`                | An Oracle Cloud image.                                     |
| **Amazon EC2**            | `amazon`             | An Amazon EC2 image.                                       |
| **Azure**                 | `azure`              | A Microsoft Azure image.                                   |
| **Google Compute Engine** | `google-compute`     | A Google Compute Engine image.                             |
| **DigitalOcean**          | `digital-ocean`      | A DigitalOcean image.                                      |
| **Linode**                | `linode`             | A Linode image.                                            |
| **OpenStack**             | `openstack`          | An OpenStack image.                                        |
| **Vagrant (VirtualBox)**  | `vagrant-virtualbox` | A Vagrant box for VirtualBox.                              |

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

### Try in a VM

**Build and Start** builds a system of your flake and starts it in QEMU, as it
is saved now. Choose another NixOS host first if the flake has more than one.
To try staged changes, use **Save and Try in a VM** on the
[Changes](applying.md#try-changes-in-a-vm) page.

The VM reads the Nix store of this machine, so it builds much faster than an
image and needs little space.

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

### Recommendations

After the current values of your configuration are evaluated, the app suggests
settings that your configuration does not have. Until then the section says
"Recommendations appear once the current values are evaluated." Examples:

- installing nh,
- deduplicating the Nix store automatically (for a nix-darwin host on a
  schedule with `nix.optimise.automatic`, because nix-darwin refuses
  `nix.settings.auto-optimise-store`),
- cleaning up old generations automatically (nh's cleaner, or
  `nix.gc.automatic` where there is no nh module, as on nix-darwin),
- turning on the NixOS manual,
- fixing option documentation that fails to evaluate,
- removing old generations when many are kept,
- updating nixpkgs when it is old.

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

## Related

- [Reviewing and applying](applying.md)
- [Packages](packages.md)
- [nix-darwin systems](darwin.md)
- [Troubleshooting](troubleshooting.md)
