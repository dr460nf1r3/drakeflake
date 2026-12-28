# Vulnerabilities

The **Vulnerabilities** page lists the packages of the running system that have
an entry in the public list of known vulnerabilities (CVEs). It always describes
this machine, also when another host is selected.

![The Vulnerabilities page with an expanded package](images/vulnerabilities.png)

## Check the system

Select **Check for Vulnerabilities**. DrakeFlake runs
[vulnix](https://github.com/nix-community/vulnix). If it is not installed, it is
built from the nixpkgs of your flake first.

vulnix downloads the CVEs of the current and the five previous years from
`nvd.nist.gov`. Later checks only fetch what changed. Nothing about your system
is sent. The download starts by itself only if you turn on the
[checks from the tray](#checks-from-the-tray).

The result stays until the next check. **The system changed since this check.**
appears after a rebuild.

A running check goes on when you select another [target](targets.md). Between a
system and a home of Home Manager, its result shows once you are back at the
target it was started for.

## Read the result

The package with the highest score comes first. Click it to see each CVE with
its description and a link to the entry.

| Score        | Meaning                                           |
| ------------ | ------------------------------------------------- |
| **critical** | CVSS 9.0 and higher                               |
| **high**     | CVSS 7.0 to 8.9                                   |
| number only  | CVSS below 7.0                                    |
| **no score** | Not rated yet, or rated with another CVSS version |

An entry does not mean that your system can be attacked. vulnix compares names
and version numbers, so:

- a CVE of another program with the same name is listed too,
- a fix that nixpkgs applied as a patch only counts when the name of the patch
  contains the CVE number,
- a package whose build description (`.drv`) is no longer in the store is
  skipped without a message.

An empty list is therefore no proof that nothing is vulnerable.

To get a fix, [update nixpkgs](inputs.md) and rebuild. **Why Is It Here?** opens
the [Installed](installed.md) page, which shows what brings the package in.

## Hide an entry

The eye button hides a CVE for this package, in every version of it. **Show
hidden** lists the hidden entries again, and the same button brings one back.

## Checks from the tray

Turn on **New vulnerabilities, from one check a day** under **Settings** →
**Notifications**. The tray then scans the running system when the last
scan is a day old. It reports only entries that this page has not shown yet and
that are not hidden. Opening the page clears the line in the tray menu.

The tray does not build vulnix. As long as it finds none, its menu says
"Vulnerabilities: check once in DrakeFlake to start". After a failed scan it tries
again a day later, and the reason is in the
[log of the tray](troubleshooting.md#the-log-file).
