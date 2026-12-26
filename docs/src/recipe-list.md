# List of recipes

What each [recipe](recipes.md) can set. Your answers decide which of these are
used. The page of a recipe in the app shows the result before you stage it.

## Apps

### Install apps from Flathub

Turns on Flatpak, which runs apps from Flathub next to those of nixpkgs. For
NixOS and Home Manager without NixOS.

- `services.flatpak.enable`
- `xdg.portal.enable`
- `xdg.portal.extraPortals`
- `services.gnome.gnome-software.enable`
- `xdg.systemDirs.data`
- The package `flatpak`

### Run AppImage files

Lets you start apps that come as a single AppImage file with a double click. For
NixOS.

- `programs.appimage.enable`
- `programs.appimage.binfmt`

### Run a Windows program

Starts programs made for Windows on Linux, without Windows. For NixOS and Home
Manager without NixOS.

- `hardware.graphics.enable`
- `hardware.graphics.enable32Bit`
- The package `bottles`
- The package `wineWow64Packages.stable`
- The package `winetricks`

### Write documents with spell check

Installs LibreOffice with a dictionary for your language. For NixOS and Home
Manager without NixOS.

- The package `libreoffice`
- The package `libreoffice-qt`
- The package `hunspell`
- The package `hunspellDicts.en_US`
- The package `hunspellDicts.en_GB-ise`
- The package `hunspellDicts.cs_CZ`
- The package `hunspellDicts.da_DK`
- The package `hunspellDicts.nl_NL`
- The package `hunspellDicts.fr-any`
- The package `hunspellDicts.de_DE`
- The package `hunspellDicts.el_GR`
- The package `hunspellDicts.hu_HU`
- The package `hunspellDicts.it_IT`
- The package `hunspellDicts.nb_NO`
- The package `hunspellDicts.pl_PL`
- The package `hunspellDicts.pt_BR`
- The package `hunspellDicts.pt_PT`
- The package `hunspellDicts.ro_RO`
- The package `hunspellDicts.ru_RU`
- The package `hunspellDicts.es_ES`
- The package `hunspellDicts.sv_SE`
- The package `hunspellDicts.tr_TR`
- The package `hunspellDicts.uk_UA`

## Audio

### Make sound work

Uses PipeWire for the sound of all programs, with speakers, headsets and
microphones. For NixOS.

- `services.pipewire.enable`
- `services.pipewire.alsa.enable`
- `services.pipewire.alsa.support32Bit`
- `services.pipewire.pulse.enable`
- `security.rtkit.enable`
- `services.pipewire.raopOpenFirewall`
- `services.avahi.enable`
- `services.pipewire.extraConfig.pipewire.airplay`
- The package `pavucontrol`

### Record and make music with low delay

Connects music programs and audio interfaces through JACK without a delay that
you hear. For NixOS.

- `services.pipewire.enable`
- `services.pipewire.alsa.enable`
- `services.pipewire.pulse.enable`
- `services.pipewire.jack.enable`
- `security.rtkit.enable`
- `musnix.enable`
- The package `qpwgraph`
- The group `audio` for your user
- The input `github:musnix/musnix`, which you add first

## Backup

### Back up my files

Copies your folders to another place every day, encrypted and with older
versions. For NixOS.

- `services.restic.backups.files.repository`
- `services.restic.backups.files.environmentFile`
- `services.restic.backups.files.passwordFile`
- `services.restic.backups.files.paths`
- `services.restic.backups.files.exclude`
- `services.restic.backups.files.initialize`
- `services.restic.backups.files.pruneOpts`

### Keep earlier versions of my files on this disk

Takes a snapshot of the home folders every hour, so you can undo a mistake. For
NixOS.

- `services.snapper.configs.home.SUBVOLUME`
- `services.snapper.configs.home.TIMELINE_CREATE`
- `services.snapper.configs.home.TIMELINE_CLEANUP`
- `services.snapper.configs.home.TIMELINE_LIMIT_HOURLY`
- `services.snapper.configs.home.TIMELINE_LIMIT_DAILY`
- `services.snapper.configs.home.TIMELINE_LIMIT_WEEKLY`
- `services.snapper.configs.home.TIMELINE_LIMIT_MONTHLY`
- `services.snapper.configs.home.TIMELINE_LIMIT_YEARLY`
- `services.zfs.autoSnapshot.enable`
- `services.zfs.autoSnapshot.weekly`
- `services.zfs.autoSnapshot.monthly`

## Desktop

### Make the screen warmer in the evening

Takes blue light out of the picture after sunset with Gammastep. For NixOS and
Home Manager without NixOS.

- `services.gammastep.enable`
- `services.gammastep.duskTime`
- `services.gammastep.dawnTime`
- `services.gammastep.provider`
- `services.gammastep.temperature.night`
- `services.gammastep.temperature.day`
- `services.geoclue2.enable`
- `services.geoclue2.appConfig.gammastep.isAllowed`
- `services.geoclue2.appConfig.gammastep.isSystem`
- `services.redshift.enable`
- `services.redshift.package`
- `services.redshift.executable`
- `services.redshift.temperature.night`
- `location.provider`

### Show a picture instead of text while starting

Hides the messages of the start behind a picture with Plymouth. For NixOS.

- `boot.plymouth.enable`
- `boot.consoleLogLevel`
- `boot.kernelParams`
- `boot.loader.timeout`

### Use a light or classic desktop

Installs Xfce, Cinnamon, Budgie or Pantheon, which look familiar and need less
than others. For NixOS.

- `services.xserver.enable`
- `services.xserver.desktopManager.xfce.enable`
- `services.desktopManager.cinnamon.enable`
- `services.desktopManager.budgie.enable`
- `services.desktopManager.pantheon.enable`
- `services.xserver.displayManager.lightdm.enable`
- `services.displayManager.defaultSession`
- `programs.gnupg.agent.pinentryPackage`
- `programs.labwc.enable`
- `services.power-profiles-daemon.enable`

### Use a tiling window manager

Installs Hyprland, Niri or Sway, which arrange the windows for you, with the
programs that they need. For NixOS.

- `programs.niri.enable`
- `services.displayManager.defaultSession`
- `programs.hyprland.enable`
- `programs.hyprland.withUWSM`
- `programs.waybar.enable`
- `programs.sway.enable`
- `programs.sway.wrapperFeatures.gtk`
- `services.gnome.gnome-keyring.enable`
- `services.displayManager.ly.enable`
- The package `alacritty`
- The package `fuzzel`
- The package `swaylock`
- The package `waybar`
- The package `kitty`
- The package `hyprlauncher`
- The package `mako`
- The package `wl-clipboard`

### Use the COSMIC desktop

Installs the desktop that System76 makes for Pop!_OS. For NixOS.

- `services.desktopManager.cosmic.enable`
- `services.displayManager.cosmic-greeter.enable`
- `environment.sessionVariables.COSMIC_DATA_CONTROL_ENABLED`

### Use the GNOME desktop

Installs GNOME with its apps and its login screen. For NixOS.

- `services.desktopManager.gnome.enable`
- `services.displayManager.gdm.enable`
- `services.gnome.core-apps.enable`
- `programs.ssh.askPassword`
- `services.power-profiles-daemon.enable`

### Use the KDE Plasma desktop

Installs Plasma with its apps and its login screen. For NixOS.

- `services.desktopManager.plasma6.enable`
- `services.displayManager.plasma-login-manager.enable`
- `services.displayManager.defaultSession`
- `programs.kde-pim.enable`
- `programs.ssh.askPassword`
- `programs.gnupg.agent.pinentryPackage`
- `services.power-profiles-daemon.enable`

## Development

### Develop Android apps

Installs Android Studio, or only the tools that talk to a phone over USB. For
NixOS and Home Manager without NixOS.

- The package `android-studio`
- The package `android-tools`

### Load project tools automatically

Gives you the compilers and tools of a project as soon as you enter its folder
in a terminal. For NixOS and nix-darwin and Home Manager without NixOS.

- `programs.direnv.enable`

### Set up Git with my name

Installs Git and puts your name and your email address on what you commit. For
NixOS and Home Manager without NixOS.

- `programs.git.enable`
- `programs.git.lfs.enable`
- `programs.git.settings.user.name`
- `programs.git.settings.user.email`
- `programs.git.signing.format`
- `programs.git.signing.key`
- `programs.git.signing.signByDefault`

### Write code in a modern editor

Installs an editor with highlighting, completion and extensions for programming.
For NixOS and nix-darwin and Home Manager without NixOS.

- The package `vscodium`
- The package `vscode`
- The package `zed-editor`
- The package `nixd`
- The package `nixfmt`

## Devices

### Copy files from my phone or a USB stick

Shows phones, cameras and USB drives in the file manager. For NixOS.

- `services.udisks2.enable`
- `services.gvfs.enable`
- `services.usbmuxd.enable`
- The package `libimobiledevice`
- The package `ifuse`

### Set up my Logitech mouse or keyboard

Shows the battery, pairs devices with their receiver and changes what the
buttons do. For NixOS.

- `programs.solaar.enable`
- `programs.solaar.userService.enable`
- `services.ratbagd.enable`
- The package `piper`

### Use Bluetooth devices

Turns Bluetooth on for headphones, keyboards, mice and game controllers. For
NixOS.

- `hardware.bluetooth.enable`
- `hardware.bluetooth.powerOnBoot`
- `services.blueman.enable`

## Gaming

### Make my games run smoother

Lets games ask for full power while they run, and adds tools to check and limit
them. For NixOS.

- `programs.gamemode.enable`
- `programs.gamescope.enable`
- The package `mangohud`
- The group `gamemode` for your user

### Play Minecraft

Installs a launcher for the Java Edition of Minecraft, which also installs mods.
For NixOS and nix-darwin and Home Manager without NixOS.

- The package `prismlauncher`
- The package `modrinth-app`

### Play games from Epic, GOG or Battle.net

Installs a program that signs in to game stores other than Steam and runs their
games. For NixOS and Home Manager without NixOS.

- `hardware.graphics.enable`
- `hardware.graphics.enable32Bit`
- The package `heroic`
- The package `lutris`
- The package `itch`

### Play my Steam games

Installs Steam with what it needs for games made for Linux and for Windows. For
NixOS.

- `programs.steam.enable`
- `programs.steam.remotePlay.openFirewall`
- `programs.steam.localNetworkGameTransfers.openFirewall`
- `programs.steam.dedicatedServer.openFirewall`
- `programs.steam.extraCompatPackages`

### Stream games to another device

Runs a game on this computer while you play on a TV, tablet, phone or laptop.
For NixOS.

- `services.sunshine.enable`
- `services.sunshine.openFirewall`
- `services.sunshine.capSysAdmin`
- The group `uinput` for your user

### Use my game controller

Sets up controllers of Xbox, PlayStation, Nintendo and others by cable,
Bluetooth or wireless adapter. For NixOS.

- `hardware.steam-hardware.enable`
- `hardware.bluetooth.enable`
- `hardware.xpadneo.enable`
- `hardware.xone.enable`
- `services.joycond.enable`

## Graphics

### Set up my AMD graphics card

Turns on 3D for all programs, and on request computing and control of the fans.
For NixOS.

- `hardware.graphics.enable`
- `hardware.graphics.enable32Bit`
- `hardware.amdgpu.opencl.enable`
- `services.lact.enable`
- `hardware.amdgpu.overdrive.enable`
- `hardware.amdgpu.legacySupport.enable`
- The package `clinfo`

### Set up my Intel graphics

Lets the graphics chip play and convert videos, which saves power. For NixOS.

- `hardware.graphics.enable`
- `hardware.graphics.extraPackages`
- The package `libva-utils`

### Set up my NVIDIA graphics card

Installs the driver of NVIDIA instead of the free one that comes with Linux. For
NixOS.

- `hardware.graphics.enable`
- `services.xserver.videoDrivers`
- `hardware.nvidia.open`
- `hardware.nvidia.branch`
- `hardware.nvidia.powerManagement.enable`

### Use both graphics chips in my NVIDIA laptop

Saves battery with the chip in the processor and uses the NVIDIA chip for games.
For NixOS.

- `hardware.nvidia.prime.intelBusId`
- `hardware.nvidia.prime.amdgpuBusId`
- `hardware.nvidia.prime.nvidiaBusId`
- `hardware.nvidia.prime.offload.enable`
- `hardware.nvidia.prime.offload.enableOffloadCmd`
- `hardware.nvidia.prime.sync.enable`
- `hardware.nvidia.powerManagement.enable`
- `hardware.nvidia.powerManagement.finegrained`

## Language

### Install more fonts

Shows the characters of all languages and emoji, and adds fonts for documents
and the terminal. For NixOS.

- `fonts.enableDefaultPackages`
- `fonts.packages`

### Set my keyboard layout

Makes the keys type what is printed on them, also on the login screen and in the
text console. For NixOS.

- `services.xserver.xkb.layout`
- `services.xserver.xkb.variant`
- `services.xserver.xkb.options`
- `console.keyMap`

### Set my language, region and time zone

Chooses the language of the menus, how dates and prices look, and the clock. For
NixOS.

- `i18n.defaultLocale`
- `i18n.extraLocaleSettings.LC_ADDRESS`
- `i18n.extraLocaleSettings.LC_IDENTIFICATION`
- `i18n.extraLocaleSettings.LC_MEASUREMENT`
- `i18n.extraLocaleSettings.LC_MONETARY`
- `i18n.extraLocaleSettings.LC_NAME`
- `i18n.extraLocaleSettings.LC_NUMERIC`
- `i18n.extraLocaleSettings.LC_PAPER`
- `i18n.extraLocaleSettings.LC_TELEPHONE`
- `i18n.extraLocaleSettings.LC_TIME`
- `time.timeZone`

### Type Chinese, Japanese or Korean

Installs an input method, which turns what you type into characters. For NixOS.

- `i18n.inputMethod.enable`
- `i18n.inputMethod.type`
- `i18n.inputMethod.fcitx5.addons`
- `i18n.inputMethod.fcitx5.waylandFrontend`
- `i18n.inputMethod.ibus.engines`

## Laptop

### Choose what happens when I close the lid

Lets the laptop sleep, lock the screen or keep running with a closed lid. For
NixOS.

- `services.logind.settings.Login.HandleLidSwitch`
- `services.logind.settings.Login.HandleLidSwitchExternalPower`
- `services.logind.settings.Login.HandleLidSwitchDocked`

### Make my laptop battery last longer

Turns on one tool that saves power, and can stop charging early to protect the
battery. For NixOS.

- `services.power-profiles-daemon.enable`
- `services.tlp.enable`
- `services.tlp.settings.START_CHARGE_THRESH_{battery}`
- `services.tlp.settings.STOP_CHARGE_THRESH_{battery}`
- `services.auto-cpufreq.enable`
- `services.thermald.enable`

### Set up my touchpad

Chooses tapping and the direction of scrolling. For NixOS.

- `services.libinput.enable`
- `services.libinput.touchpad.tapping`
- `services.libinput.touchpad.naturalScrolling`
- `services.libinput.touchpad.disableWhileTyping`

## Networking

### Connect to Wi-Fi

Lets you pick wireless networks from your desktop or in a terminal. For NixOS.

- `networking.networkmanager.enable`
- `hardware.enableRedistributableFirmware`
- `programs.nm-applet.enable`
- `networking.networkmanager.wifi.backend`
- The group `networkmanager` for your user

### Connect to a VPN

Sends your traffic through a VPN provider or into the network at work. For
NixOS.

- `networking.wg-quick.interfaces.vpn.configFile`
- `networking.wg-quick.interfaces.vpn.autostart`
- `services.mullvad-vpn.enable`
- `services.mullvad-vpn.gui.enable`

### Encrypt my DNS requests

Hides from your internet provider which names you look up, and keeps others from
changing the answers. For NixOS.

- `services.resolved.enable`
- `services.resolved.settings.Resolve.DNS`
- `services.resolved.settings.Resolve.DNSOverTLS`
- `services.resolved.settings.Resolve.Domains`
- `programs.captive-browser.enable`
- `programs.captive-browser.interface`

### Let other devices reach a program

Opens a port in the firewall, for a server, a game or a web page on this
computer. For NixOS.

- `networking.firewall.allowedTCPPorts`
- `networking.firewall.allowedUDPPorts`
- `networking.firewall.interfaces.{answer.interface}.allowedTCPPorts`
- `networking.firewall.interfaces.{answer.interface}.allowedUDPPorts`

### Log in over SSH from another computer

Turns on the SSH server, so you can use this computer from a terminal elsewhere.
For NixOS.

- `services.openssh.enable`
- `services.openssh.settings.PasswordAuthentication`
- `services.openssh.settings.KbdInteractiveAuthentication`
- `services.openssh.settings.PermitRootLogin`
- `users.users.{user}.openssh.authorizedKeys.keys`

### Open the shared folders of my NAS

Connects a folder of a NAS or of another computer to a folder here, as soon as
you open it. For NixOS.

- `fileSystems."/mnt/nas".device`
- `fileSystems."/mnt/nas".fsType`
- `fileSystems."/mnt/nas".options`

### Reach my devices from everywhere

Connects your devices with Tailscale, as if they were in the same network. For
NixOS.

- `services.tailscale.enable`
- `services.tailscale.openFirewall`
- `services.tailscale.useRoutingFeatures`

### Share a folder with Windows and other computers

Shows a folder of this computer in the network view of Windows, macOS and Linux.
For NixOS.

- `services.samba.enable`
- `services.samba.openFirewall`
- `services.samba.settings.share`
- `services.samba-wsdd.enable`
- `services.samba-wsdd.openFirewall`

### Share files between my devices

Keeps folders the same on several devices with Syncthing, or connects your phone
with KDE Connect. For NixOS and Home Manager without NixOS.

- `services.syncthing.enable`
- `services.syncthing.user`
- `services.syncthing.group`
- `services.syncthing.dataDir`
- `services.syncthing.openDefaultPorts`
- `networking.firewall.allowedTCPPorts`
- `networking.firewall.allowedUDPPorts`
- `programs.kdeconnect.enable`
- `programs.kdeconnect.package`
- `services.kdeconnect.enable`
- `networking.firewall.allowedTCPPortRanges`
- `networking.firewall.allowedUDPPortRanges`

## Printing

### Print and scan

Finds printers and scanners in your network or on a USB cable. For NixOS.

- `services.printing.enable`
- `services.printing.drivers`
- `services.avahi.enable`
- `services.avahi.nssmdns4`
- `services.avahi.openFirewall`
- `services.ipp-usb.enable`
- `hardware.sane.enable`
- `hardware.sane.extraBackends`
- The package `simple-scan`
- The group `scanner` for your user
- The group `lp` for your user

## Security

### Block password guessing on my server

Locks out addresses that fail to log in over SSH again and again, with Fail2ban.
For NixOS.

- `services.fail2ban.enable`
- `services.fail2ban.maxretry`
- `services.fail2ban.bantime`
- `services.fail2ban.bantime-increment.enable`
- `services.fail2ban.bantime-increment.maxtime`
- `services.fail2ban.ignoreIP`

### Confirm my login with a YubiKey

Lets you touch a security key instead of typing your password, or asks for both.
For NixOS.

- `security.pam.services.sudo.u2f.enable`
- `security.pam.services.login.u2f.enable`
- `security.pam.services.cosmic-greeter.u2f.enable`
- `security.pam.services.sudo.u2f.control`
- `security.pam.services.login.u2f.control`
- `security.pam.services.cosmic-greeter.u2f.control`
- `security.pam.u2f.settings.cue`
- `security.pam.u2f.settings.nouserok`

### Give a user admin rights

Lets someone change the system with the command sudo, with or without a
password. For NixOS.

- `security.sudo.wheelNeedsPassword`
- `security.sudo-rs.wheelNeedsPassword`
- The group `wheel` for your user

### Turn on Secure Boot

Signs your system with your own key, so the computer starts nothing else. Some
Windows games ask for it. For NixOS.

- `boot.loader.limine.enable`
- `boot.loader.limine.secureBoot.enable`
- `boot.lanzaboote.enable`
- `boot.lanzaboote.pkiBundle`
- The package `sbctl`
- The input `github:nix-community/lanzaboote/v1.2.0`, which you add first

### Unlock with my fingerprint

Uses the fingerprint reader for the lock screen and to confirm admin rights.
Your password keeps working. For NixOS.

- `services.fprintd.enable`
- `security.pam.services.login.fprintAuth`
- `security.pam.services.cosmic-greeter.fprintAuth`
- `services.fprintd.tod.enable`
- `services.fprintd.tod.driver`

## Server

### Block ads for all devices at home

Runs AdGuard Home, a name server that does not answer for ads and trackers. For
NixOS.

- `services.adguardhome.enable`
- `services.adguardhome.openFirewall`
- `networking.firewall.allowedTCPPorts`
- `networking.firewall.allowedUDPPorts`

### Control my smart home

Runs Home Assistant, which connects lights, sensors and other devices of many
makers. For NixOS.

- `services.home-assistant.enable`
- `services.home-assistant.config`
- `services.home-assistant.extraComponents`
- `networking.firewall.allowedTCPPorts`

### Host my own cloud with Nextcloud

Keeps your files, calendars and contacts on this computer and syncs them to your
devices. For NixOS.

- `services.nextcloud.enable`
- `services.nextcloud.package`
- `services.nextcloud.hostName`
- `services.nextcloud.config.dbtype`
- `services.nextcloud.database.createLocally`
- `services.nextcloud.config.adminuser`
- `services.nextcloud.config.adminpassFile`
- `services.nginx.enable`
- `services.nextcloud.https`
- `services.nginx.virtualHosts.{answer.domain}.enableACME`
- `services.nginx.virtualHosts.{answer.domain}.forceSSL`
- `security.acme.defaults.email`
- `networking.firewall.allowedTCPPorts`

### Host my own password manager

Runs Vaultwarden, a server for the apps and browser extensions of Bitwarden. For
NixOS.

- `services.vaultwarden.enable`
- `services.vaultwarden.config.DOMAIN`
- `services.vaultwarden.config.ROCKET_ADDRESS`
- `services.vaultwarden.config.ROCKET_PORT`
- `services.vaultwarden.config.SIGNUPS_ALLOWED`
- `services.vaultwarden.backupDir`

### Keep my photos on my own server

Runs Immich, which saves the photos of your phone and shows them in the browser.
For NixOS.

- `services.immich.enable`
- `services.immich.mediaLocation`
- `services.immich.host`
- `services.immich.openFirewall`
- `services.immich.machine-learning.enable`
- `systemd.tmpfiles.settings.photos`

### Put my own services behind a secure address

Gives a service on this computer a name with HTTPS instead of an address with a
port number. For NixOS.

- `services.caddy.enable`
- `services.caddy.email`
- `services.caddy.virtualHosts.{answer.domain}.extraConfig`
- `services.nginx.enable`
- `services.nginx.recommendedProxySettings`
- `services.nginx.virtualHosts.{answer.domain}.enableACME`
- `services.nginx.virtualHosts.{answer.domain}.forceSSL`
- `services.nginx.virtualHosts.{answer.domain}.locations."/".proxyPass`
- `services.nginx.virtualHosts.{answer.domain}.locations."/".proxyWebsockets`
- `services.nginx.virtualHosts.{answer.domain}.extraConfig`
- `security.acme.defaults.email`
- `networking.firewall.allowedTCPPorts`

### Stream my films and music at home

Runs a media server for your TV, phone and browser. For NixOS.

- `services.jellyfin.enable`
- `services.jellyfin.openFirewall`
- `services.jellyfin.hardwareAcceleration.enable`
- `services.jellyfin.hardwareAcceleration.type`
- `services.jellyfin.hardwareAcceleration.device`
- `services.jellyfin.transcoding.enableHardwareEncoding`
- `services.jellyfin.transcoding.hardwareDecodingCodecs.h264`
- `hardware.graphics.enable`
- `hardware.graphics.extraPackages`
- `users.users.jellyfin.extraGroups`
- `services.navidrome.enable`
- `services.navidrome.settings.MusicFolder`
- `services.navidrome.settings.Address`
- `services.navidrome.openFirewall`
- `services.plex.enable`
- `services.plex.openFirewall`
- `systemd.tmpfiles.settings.media`

## System

### Choose between Windows and NixOS at start

Shows Windows in the boot menu and keeps the clock right in both systems. For
NixOS.

- `boot.loader.systemd-boot.edk2-uefi-shell.enable`
- `boot.loader.systemd-boot.windows.windows.efiDeviceHandle`
- `boot.loader.systemd-boot.windows.windows.title`
- `boot.loader.grub.useOSProber`
- `boot.loader.limine.extraEntries`
- `time.hardwareClockInLocalTime`
- `boot.supportedFilesystems`

### Free disk space by itself

Deletes old versions of the system regularly, and what nothing uses any more.
For NixOS.

- `nix.gc.automatic`
- `nix.gc.dates`
- `nix.gc.options`
- `nix.optimise.automatic`
- `boot.loader.systemd-boot.configurationLimit`
- `boot.loader.grub.configurationLimit`

### Run programs I downloaded

Starts ordinary Linux programs that were not made for NixOS. For NixOS.

- `programs.nix-ld.enable`
- `programs.nix-ld.libraries`
- The package `steam-run`

### Stop freezes when the memory is full

Gives the system more room when many programs are open. For NixOS.

- `zramSwap.enable`
- `swapDevices`
- `systemd.oomd.enable`
- `systemd.oomd.enableUserSlices`

### Update the firmware of my computer

Gets new firmware from the makers of your computer, its disks and its devices.
For NixOS.

- `services.fwupd.enable`

### Update the system by itself

Fetches new versions regularly and installs them in the background. For NixOS.

- `system.autoUpgrade.enable`
- `system.autoUpgrade.flake`
- `systemd.services.nixos-upgrade.preStart`
- `programs.git.enable`
- `programs.git.config`
- `system.autoUpgrade.dates`
- `system.autoUpgrade.operation`
- `system.autoUpgrade.allowReboot`
- `system.autoUpgrade.rebootWindow`

## Terminal

### Improve my prompt and terminal tools

Shows more in the prompt, jumps to folders and searches files and old commands.
For NixOS and Home Manager without NixOS.

- `programs.starship.enable`
- `programs.zoxide.enable`
- `programs.fzf.keybindings`
- `programs.fzf.fuzzyCompletion`
- `programs.atuin.enable`
- `environment.variables.FZF_CTRL_R_COMMAND`
- `programs.fzf.enable`
- `programs.fzf.historyWidget.command`

### Set up a text editor for the terminal

Installs Neovim or Helix and opens it whenever a program wants you to edit text.
For NixOS and Home Manager without NixOS.

- `programs.neovim.enable`
- `programs.neovim.defaultEditor`
- `programs.neovim.viAlias`
- `programs.neovim.vimAlias`
- `environment.variables.EDITOR`
- `programs.neovim.sideloadInitLua`
- `programs.helix.enable`
- `programs.helix.defaultEditor`
- The package `helix`

### Use a friendlier shell in the terminal

Gives the terminal suggestions, colours and better completion while you type.
For NixOS and Home Manager without NixOS.

- `programs.fish.enable`
- `users.users.{user}.shell`
- `programs.zsh.enable`
- `programs.zsh.autosuggestions.enable`
- `programs.zsh.syntaxHighlighting.enable`
- `programs.zsh.autosuggestion.enable`

## Virtualisation

### Run Android apps on Linux

Opens apps for Android phones in windows on your desktop with Waydroid. For
NixOS.

- `virtualisation.waydroid.enable`

### Run another system in a virtual machine

Sets up virt-manager to run Windows or another Linux in a window. For NixOS.

- `virtualisation.libvirtd.enable`
- `programs.virt-manager.enable`
- `security.polkit.enable`
- `virtualisation.libvirtd.qemu.swtpm.enable`
- `virtualisation.libvirtd.qemu.vhostUserPackages`
- `virtualisation.spiceUSBRedirection.enable`
- `networking.firewall.trustedInterfaces`
- The group `libvirtd` for your user

### Run containers

Sets up Podman or Docker to run apps and services from container images. For
NixOS.

- `virtualisation.podman.enable`
- `virtualisation.podman.dockerCompat`
- `virtualisation.podman.defaultNetwork.settings.dns_enabled`
- `virtualisation.docker.enable`
- `virtualisation.docker.rootless.enable`
- `virtualisation.docker.rootless.setSocketVariable`
- The package `podman-compose`
- The package `docker-compose`
- The package `distrobox`
- The group `docker` for your user

### Use VirtualBox

Runs virtual machines that were made with VirtualBox. For NixOS.

- `virtualisation.virtualbox.host.enable`
- `virtualisation.virtualbox.host.enableExtensionPack`
- `boot.blacklistedKernelModules`
- The group `vboxusers` for your user
