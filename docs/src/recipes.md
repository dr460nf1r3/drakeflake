# Recipes

A recipe is a goal such as "Play my Steam games". The **Recipes** page asks a
few questions about the goal, shows which options and packages the answers need,
and stages them. Nothing is applied until you do so on the
[Changes](applying.md) page.

| Recipe                                 | What it sets                                                                                                                                                                            |
| -------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **Play my Steam games**                | `programs.steam.enable`, and on request the firewall for Remote Play, for local game transfers and for a game server, and Proton GE                                                     |
| **Make my laptop battery last longer** | One of `services.power-profiles-daemon.enable`, `services.tlp.enable` and `services.auto-cpufreq.enable`, on request a charge limit with TLP, and `services.thermald.enable`            |
| **Install apps from Flathub**          | `services.flatpak.enable` with the portal it needs, and on request GNOME Software. For a user of Home Manager, the `flatpak` package and the folder in which the desktop looks for apps |

The recipes are for NixOS. For a Home Manager configuration without NixOS the
page only lists **Install apps from Flathub**, and for nix-darwin it is empty.

## Use a recipe

1. Open **Recipes** and select one, or search for the goal in the
   [Overview](overview.md#search-everything).
2. Answer the questions. Questions that few people need are under **More**.
3. Read the list below **Result**. Each entry shows the value now and the value
   after staging. If a file of yours sets the option already, the file is named.
4. Click **Stage**. Either all settings are staged or none of them.
5. Review the changes and [apply](applying.md#applying) them.
6. Go through the list below **After Applying** and tick what is done. DrakeFlake
   does not run the commands in this list. The page also says when you have to
   restart the computer or log in again.

If everything is set already, the page says so and there is nothing to stage.

### Keep a value of your own

A recipe replaces a value that differs from what it needs. If you want to keep
yours, tick **Keep Mine** on that entry. A setting from another file stays in
that file, and the value in the generated file takes precedence over it. Lists
are not replaced. The recipe only adds what is missing.

An entry marked **change by hand** is a list that you wrote as an expression in
the app. The recipe cannot add to it and cannot be staged until you did.

### Unfree packages

Steam is unfree. If your configuration does not allow it, the page shows a
message, and **Stage** stays disabled until you click **Allow…** and choose what
to allow. See
[Allow unfree, insecure and broken packages](packages.md#allow-unfree-insecure-and-broken-packages).

### Two tools for the same job

TLP and power-profiles-daemon cannot run together, and NixOS refuses to build a
system with both. The same is true for other tools that manage power. If such
a tool is on, the page names its option and waits for you to click
**Turn It Off**. A tool that you only staged counts as well.

### Limit the charge of the battery

Choose **TLP** and turn on **Stop charging at 80 percent**. This sets
`START_CHARGE_THRESH_BAT0` to 75 and `STOP_CHARGE_THRESH_BAT0` to 80 in
`services.tlp.settings`. If the laptop has a battery named `BAT1`, the same is
set for `BAT1`.

The name of the battery is read from this computer, so the answer is not offered
if you selected the configuration of another host. Not every laptop supports
the limit. After applying, run `sudo tlp-stat -b`, which lists what TLP can do
with your battery.

## An answer is missing

DrakeFlake checks every option of a recipe against the version of NixOS and Home
Manager that your flake uses. An answer whose option does not exist there is
left out, and the reason is shown below the question. If the recipe needs the
option in any case, the whole recipe is not available and its entry in the list
names the option.

## Change your answers

DrakeFlake remembers the answers and the ticks for each target on this computer.
They are not part of your flake. Open the recipe again, change an answer and
click **Stage**. Settings that only the old answers needed are taken out.

## Remove a recipe

Open the recipe and click **Remove**. This stages the removal of what the recipe
set, so you still have to apply it. It leaves alone:

- settings that you changed after the recipe set them,
- settings that another recipe needs,
- the permission for an unfree package. To take it back, remove it under
  **Managed by DrakeFlake** on the **Changes** page.

What you did by hand stays too. For example, apps that you installed from Flathub
are not deleted.

## Related

- [Reviewing and applying](applying.md)
- [Searching and changing options](options.md)
- [Packages](packages.md)
- [Home Manager](home-manager.md)
