# Recipes

A recipe is a goal such as "Play my Steam games". The **Recipes** page asks a
few questions about the goal, shows which options and packages the answers need,
and stages them. Nothing is applied until you do so on the
[Changes](applying.md) page.

The [list of recipes](recipe-list.md) names all of them with the options they can
set. The page shows the ones for your configuration. Most are for NixOS. A Home
Manager configuration without NixOS and nix-darwin have fewer.

## Use a recipe

1. Open **Recipes** and select one, or search for the goal in the
   [Overview](overview.md#search-everything). The list is grouped by category,
   and the picker below the search leaves only one category. A recipe is tagged
   **staged** once you staged it and **set up** once it is saved.
2. Answer the questions. Questions that few people need are under **More
   Questions**.
3. Read the list below **Result**. Each entry shows the value now and the value
   after staging. If a file of yours sets the option already, the file is named.
4. Click **Stage**. Either all settings are staged or none of them. If the
   button is disabled, a line at the top of the page says why.
5. Review the changes and [apply](applying.md#applying) them.
6. Go through the list below **After Applying** and tick what is done. DrakeFlake
   does not run the commands in this list. The page also says when you have to
   restart the computer or log in again.

If everything is set already, the page says so and there is nothing to stage.

### Keep a value of your own

A recipe replaces a value that differs from what it needs. If you want to keep
yours, tick **Keep mine** on that entry. A setting from another file stays in
that file, and the value in the generated file takes precedence over it. Lists
are not replaced. The recipe only adds what is missing.

An entry marked **change by hand** is a list that you wrote as an expression in
the app. The recipe cannot add to it and cannot be staged until you did.

### Type an answer

Some questions have a field for text, for example for the public key of another
computer. If the app cannot use what you typed, the reason is shown below the
field and **Stage** stays disabled.

A recipe never asks for a password or a private key itself. It asks for the path
of a file that holds it. The file must not be in your flake or in the Nix store,
where everyone who uses the computer can read it. If you use
[sops-nix](secrets.md), choose one of your secrets under **Suggestions**.

### Choose the user

Some settings are for one user, for example the membership in a group. If your
configuration has several users who can log in, the page asks
**For which user?**

### Refused answers

Some answers do harm together. For example, SSH without passwords and without a
key locks everyone out. The page then says why, and you cannot stage the recipe
until you change an answer.

A step below **Before Applying** can be needed too, such as reading a licence. The
app does not accept a licence for you. Tick the step when you are done with it.

### Recipes that need another flake

If a recipe needs a module that is not part of nixpkgs, the page names the flake.
Click **Add Input…** to add it as described in
[Add an input](inputs.md#add-an-input). Apply that first, then open the recipe
again.

### Unfree packages

Steam and the driver of NVIDIA are unfree. If your configuration does not allow
a package that the recipe needs, the page shows a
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

### Graphics cards from NVIDIA

The recipe **Set up my NVIDIA graphics card** is offered on a computer with such
a card. The app does not know which driver generation your card needs, so it asks.
A wrong answer can leave the screen black after a restart. In that case start the
previous version from the boot menu and choose another answer.

The driver for the generation Kepler needs a line that accepts the licence of
NVIDIA. You have to add it to a file of your own.

## An answer is missing

DrakeFlake checks every option of a recipe against the version of NixOS and Home
Manager that your flake uses. An answer whose option does not exist there is
left out, and the reason is shown below the question. If the recipe needs the
option in any case, the whole recipe is not available. It stands at the end of
its category, and its entry in the list names the option.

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

- [List of recipes](recipe-list.md)
- [Reviewing and applying](applying.md)
- [Searching and changing options](options.md)
- [Packages](packages.md)
- [Home Manager](home-manager.md)
