# Pull Requests

The **Pull Requests** page follows changes on GitHub until they run on your
system. For each pull request it shows whether the change is merged, in your
channel, in your `flake.lock` and in the running system.

## Track a pull request

1. Click **Add Pull Request…**.
2. Enter the number of a nixpkgs pull request, for example `605218`. For
   another input, paste the address, for example
   `https://github.com/nix-community/home-manager/pull/8123`. The short form
   `nix-community/home-manager#8123` works as well.
3. Click **Add**. If you close the sheet before GitHub has answered, the pull
   request is not added.

Only repositories that your flake locks as an input from GitHub can be tracked.
The sheet lists them. For any other repository it says "No input of this flake
locks …". Inputs from GitLab, SourceHut or a plain git server are not
supported, and neither are private repositories.

If two inputs lock the same repository, such as `nixpkgs` and `nixpkgs-stable`,
the sheet asks for the **Input:**. An input called `nixpkgs` is chosen first.

## Read the steps

![The Pull Requests page with four pull requests](images/pull-requests.png)

A merged pull request shows the steps it has to pass. Reached steps are filled.
Hold the pointer over a step to see when the app last looked.

| Step            | Reached when                                                  | Shown for                                         |
| --------------- | ------------------------------------------------------------- | ------------------------------------------------- |
| **Merged**      | GitHub reports the pull request as merged.                    | every input                                       |
| the main branch | `master` or the release branch has the change.                | nixpkgs, after a merge into a staging branch      |
| the channel     | The channel your input follows has the change.                | nixpkgs, unless the input follows the main branch |
| **Your lock**   | The revision in your `flake.lock` has the change.             | every input                                       |
| **Running**     | The nixpkgs the running system was built from has the change. | nixpkgs, when the selected host is this machine   |

The line below the steps says what is missing:

- "Merged. Waiting for nixos-unstable." The channel has not moved past the
  change yet. nixpkgs channels advance when their tests pass, which can take
  days. If the input follows another channel later, this step is checked again.
- "Your next update of nixpkgs brings it." **Update nixpkgs** in the row runs the
  same update as the [Inputs](inputs.md#update-your-inputs) page. It changes
  only `flake.lock`.
- "The current flake.lock is not checked yet." The lock file changed since the
  last check.
- "Your flake.lock has it. Your next rebuild brings it." **Rebuild…** opens the
  [Changes](applying.md) page, where you apply or rebuild.

The sidebar counts the pull requests that your next update brings.

Some pull requests never arrive by an update, and the row says why:

- The input is pinned to a fixed revision, or to a tarball on
  `releases.nixos.org`. Change the address in `flake.nix` to get the change.
- The change goes to another release than the one your input follows, for
  example `release-26.05` while the input follows `nixos-unstable`. Look for a
  second pull request with the same change for your release.

> **Note:** A step says that the merge commit is in the history. If the change
> was reverted later, the step stays reached.

## Use a package before it arrives

If you need a fix that is still in a nixpkgs pull request, you can take one
package from there. The rest of your system stays on your nixpkgs.

![The package cowsay found in an open pull request](images/pull-request-package.png)

1. Open the menu of the row and choose **Use a Package From This…**.
2. Check the name in **Package**. The app suggests it from the changed files or
   from the title. If several names fit, click the right one.
3. Optionally enter in **Note (optional)** why you need it. The note is shown
   on the Inputs page.
4. Click **Look Up**. The app downloads the newest commit of the pull request,
   which is about 50 MB, and shows the version of the package.
5. Click **Stage** and [apply](applying.md) the change.

> **Warning:** A pull request that is not merged is code of a stranger. Nobody
> has to have reviewed it. Building and starting the package runs that code on
> your system. Read the changes on GitHub first.

The package stays at this commit, also when the pull request gets new commits.
[Inputs](inputs.md#packages-pinned-by-drakeflake) lists it with **Update** and
**Remove**. The row of the pull request shows "used for …".

As soon as your `flake.lock` has the change, the row offers **Use the Normal Package**.
It stages the package from your nixpkgs and removes the pinned
one. This does not happen by itself.

The menu entry is disabled for a pull request of another repository, for one
that was closed without a merge, and when your `flake.lock` has the change
already. Packages of a pull request are usually not in a binary cache, so
expect to build them.

To use a pull request of the program itself, add it as a patch while you
[customise the package](packages.md#add-patches-and-flags).

## Check again

While the app runs, it checks the list every 60 minutes, and right away when
`flake.lock` or the running system changed. To ask GitHub at any other time,
click **Check Pull Requests**. **Settings** → **Integrations** changes this:

| Setting                             | What it controls                                                                               |
| ----------------------------------- | ---------------------------------------------------------------------------------------------- |
| **Check GitHub:**                   | Who checks without being asked, and how often in minutes (15 to 1440).                         |
| **Use the login of the GitHub CLI** | Whether requests carry your GitHub login, see [Use your GitHub login](#use-your-github-login). |

With **Only when asked**, nothing is sent before you click **Check Pull Requests** or
**Add**. The settings are stored in `config.toml`:

```toml
[pull_requests]
check = "app_tray"
check_minutes = 60
github_login = false
```

If a check fails, for example without a network, the next one follows after the
same interval.

The app asks as little as it can. A step that was reached in a branch is not
asked again, and nothing is asked twice about the same revision. A pull request
that was closed without a merge can be reopened, so **Check Pull Requests** asks about it
again. The automatic check does not.

GitHub answers 60 requests an hour without a login. Everything behind the same
internet address shares them. When they are used up, the page says when GitHub
answers again. Until then the list shows what was known before. `git ls-remote`
finds the newest revision of a channel and does not count.

### Checks from the tray

With **While DrakeFlake or the tray runs** (the default), `drakeflake-tray`
checks the list while the app is closed. The tray must be running, see
[Starting the tray](inputs.md#starting-the-tray). It uses every
[target](targets.md) with **Tray checks** on.

The tray notifies you when your next update brings a change, for example with
"nixpkgs #605218 reached nixos-unstable". It does this once for each pull
request, also after a restart. When several arrive together, one notification
lists them. The tray menu keeps a line for each until your `flake.lock` has the
change.

A failed check is written to the log and does not notify you.
`drakeflake-tray --check-once` prints the lines of the menu and the error of a
failed check, but does not send the notification.

### Use your GitHub login

If 60 requests an hour are not enough, install the
[GitHub CLI](https://cli.github.com), log in with `gh auth login`, and turn on
**Use the login of the GitHub CLI**. GitHub then allows 5000 requests an hour.

Each check runs `gh auth token` and passes the token to `curl` on its standard
input. The token is not stored and does not appear in the log or in the process
list. It is only sent to `api.github.com`.

If `gh` is missing or not logged in, the check goes on without a login and the
page says "Asked GitHub without a login". If GitHub refuses the token, the page
says so and nothing is checked. Log in again with `gh auth login`, or turn the
setting off.

## Remove pull requests

Open the menu of a row to choose **Open on GitHub**, **Copy Link** or **Stop Tracking**. Pull requests that reached the last step move below **Done**.
**Clear Done** removes all of them from the list.

Each flake has its own list. The lists are stored in
`~/.local/state/drakeflake/pulls/pull-requests.json`. If the file cannot be
read, the app renames it to `pull-requests.unreadable` and starts with an empty
list.

## Related

- [Flake inputs](inputs.md)
- [Reviewing and applying](applying.md)
- [Privacy and security](security.md#network-access)
