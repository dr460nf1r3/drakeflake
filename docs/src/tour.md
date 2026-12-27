# A tour of the app

The tour changes one setting of your own flake with you: it finds an option,
reads it, stages a value, opens the file the app would write and points at the
place where you apply it. It runs on the flake and host that are loaded.

The tour only points and explains. It never presses a button that writes, builds
or switches. **Apply** still works while the tour runs, so press it only when you
want to apply your staged changes.

## Start the tour

The Overview shows a card with **Take the Tour** and **No Thanks** once a system
is loaded. After **No Thanks** the card does not come back. To start the tour
later:

- click **Settings → System → Take the Tour**, or
- choose **Help → Take the Tour** in the menu, or
- type "tour" into the search on the [Overview](overview.md) and choose
  **Take the Tour**.

The first step waits until the options of the host are loaded. The first time
this takes a few minutes. The bar of the tour is at the bottom of the window, and
a frame marks the control it talks about. If you went to another page, click
**Show the Page** to return.

## The steps

To do the same without the tour, follow these steps yourself.

1. Open **Options** and type a word into the search field, for example `htop`.
   For a setting of your home, open **Home Manager** instead.
2. Click an option, for example `programs.htop.enable`. The details open next to
   the list.
3. Read **Current Value**. **Set in:** names the file that sets the option. If
   it is missing, the option has its default.
4. Choose another value under **Change** and click **Stage Change**. The value is
   now on the **Changes** page. The files of your flake are still the same.
5. Open **Changes** and click **Review and Apply…** to see the file the app would
   write.
6. Choose how to apply next to **Apply:**. The button **Apply** writes the file,
   builds the system and switches to it. See
   [Reviewing and applying](applying.md).
7. To drop the example, click **Unstage** next to it.

What the tour suggests depends on the host. You can open any other option
instead.

| Host                         | Suggested option                                   |
| ---------------------------- | -------------------------------------------------- |
| NixOS with Home Manager      | `home-manager.users.<name>.programs.btop.enable`   |
| NixOS without Home Manager   | `programs.htop.enable`, as NixOS has none for btop |
| Home Manager on its own      | `programs.btop.enable`                             |
| nix-darwin with Home Manager | `home-manager.users.<name>.programs.btop.enable`   |
| nix-darwin without it        | None. Search for one, for example `programs.zsh`   |

On a host that can only be saved here, the tour points at **Save** and says
where to build it.

## Stop and continue

**Skip Tour** or <kbd>Esc</kbd> ends the tour before the last step. Start it again to go on
at the same step.

If you quit the app during the tour, the card on the Overview offers
**Continue the Tour** at the next start. The tour begins at the search again when
another flake or host is loaded, or when the option no longer exists.

A value you staged stays staged when the tour stops. The last step offers
**Unstage** and **Keep** for it, and has no **Skip Tour**. Changes you staged before the tour are not
touched.

## Related

- [Overview and search](overview.md)
- [Searching and changing options](options.md)
- [Reviewing and applying](applying.md)
