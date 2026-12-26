# Services

A service is a program that systemd starts in the background, such as the SSH
server or a backup. The **Services** page shows which services run, what they
write to their log, and which of your settings brought them. It exists on NixOS
and for a Home Manager configuration on Linux.

## Find a service

Failed services come first. Below them are the services and timers that your
configuration defines, including those that NixOS modules define for you. Tick
the box below the search field to list every other unit as well, for example
mounts, sockets and the units of systemd itself.

| State              | Meaning                                                         |
| ------------------ | --------------------------------------------------------------- |
| **running**        | The program runs                                                |
| **active**         | It did its work and has no running program, or it is mounted    |
| **waiting**        | A timer that waits for its next time                            |
| **not running**    | Stopped, or not started since the computer was switched on      |
| **keeps crashing** | The program ended with an error and systemd will start it again |
| **failed**         | The program ended with an error and systemd does not try again  |

The tag **your user** marks a unit that belongs to your login session and not to
the whole system.

The states are read every three seconds while the page is open. If another host
of the flake is selected, the page lists its services without a state, because
DrakeFlake only asks the systemd of this computer.

## Read the log

Click a service and select **Show Log**. The last 200 lines appear, and new
lines are added while the service stays open. At most 256 KiB are kept.

If you may not read the log of system services, the page says so. Add the group
`systemd-journal` to `users.users.<name>.extraGroups`, switch and log in again.

A program can write passwords or tokens to its log. DrakeFlake keeps the text in
memory only. It is not written to the log file of the app or to the **Console**.
Check what you copy before you send it to someone.

## Find the setting behind a service

**Settings** in the opened service shows where it comes from:

- If one of your files defines the service, the file and the line are listed.
- If a module of NixOS or Home Manager defines it, the options of the same
  module are listed. Those that are turned on come first. For `sshd.service`
  this is `services.openssh.enable`. A module can declare options for more than
  one service, so check that the option fits.
- **Change the unit itself** opens the entry of `systemd.services`, where you can
  add for example an environment variable or a dependency.

A service that comes from a package without a definition links to
`systemd.packages`. For a service made by hand or by another program, the page
says that your configuration does not define it.

## Start, stop or restart a service

Only the actions that the service allows in its state are offered. **Reload Its
Settings** asks the program to read its configuration again without a restart.

The command runs on the **Console** page. For a service of the system, systemd
asks for an administrator password through polkit. If polkit is turned off
(`security.polkit.enable = false`), the command runs with `sudo`. A service of
your user needs no password.

> **Note:** **Stop…** asks first. A stop lasts until the next start of the
> computer or the next switch. To turn a service off for good, change its
> option.

For **Restart…** DrakeFlake asks first. That is the case for a service that can
end your session or cut the network, for example `display-manager.service` or
`NetworkManager.service`.

## After a switch

DrakeFlake compares the failed services from before a switch with those after
it, and looks again ten seconds later. A service that failed before the switch
is not counted. If new ones failed, the **Console** says so, and
**Show Services** opens this page with the first one. They are marked
**since the last switch**. If one fails later than that, the tray reports it
under **Failed services**, see [Flake inputs](inputs.md).
