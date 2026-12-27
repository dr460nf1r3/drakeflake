# Secrets

The **Secrets** page lists the files in your flake that are encrypted with
[sops](https://github.com/getsops/sops), and shows which secret of
[sops-nix](https://github.com/Mic92/sops-nix) comes from which file.

![A file with its secrets, a missing key and the recipients](images/secrets.png)

DrakeFlake never decrypts a file. The names of the keys and the recipients are
readable without your key, the values are not.

## Edit files

Select **Edit** next to a file. A terminal opens and runs `sops` on it. sops
decrypts the file, opens it in your editor and encrypts it again when you close
the editor.

To edit several files, tick them and select **Edit Selected**. They open one
after the other in the same terminal.

- sops needs your private key. It reads age keys from
  `~/.config/sops/age/keys.txt` (on macOS
  `~/Library/Application Support/sops/age/keys.txt`) or from the file named in
  `SOPS_AGE_KEY_FILE`. Without a matching key, it ends with
  `Failed to get the data key required to decrypt the SOPS file`.
- The editor is `SOPS_EDITOR`, then `EDITOR`, then vim, nano or vi.
- If sops is not installed, it is built from the nixpkgs of your flake first.
- sops runs as your user, so it cannot write to a flake that belongs to root.

The new values reach the system with the next rebuild.

## Create a file

Select **New File…** and enter a path inside the flake, for example
`secrets/wifi.yaml`. The extension decides the format: `.yaml`, `.json`, `.env`
and `.ini`. Any other file is encrypted as a whole.

This needs a `.sops.yaml` with a rule that matches the path:

```yaml
creation_rules:
  - path_regex: secrets/[^/]+\.yaml$
    age: age1...
```

In a git repository, Nix only sees files that git knows. A new file is marked
**not in git** until you select **Add to Git** in its details.

## Read the details

Select a file to see its secrets, each with the key in the file, the path on
the system, and the owner, group and mode when they are known.

| Mark                        | Meaning                                                                   |
| --------------------------- | ------------------------------------------------------------------------- |
| **not in the file**         | The configuration asks for a key the file does not have. Activation fails |
| **Not used by this system** | No secret of this host uses the key. Another host still can               |
| **not applied**             | DrakeFlake declares the secret, but the system does not have it yet       |
| **Can be decrypted by**     | The public keys the file is encrypted for. **Copy Key** copies a long one |

sops-nix ignores the key of a secret with the format `dotenv`, `ini` or `binary`
and places the whole file, so the first two marks do not appear for it.

**Update Recipients** encrypts the file again for the keys that `.sops.yaml`
lists now, for example after you added a host. sops shows the difference and
asks before it writes. The button is disabled when there is no `.sops.yaml`.

## Declare a secret

A key only reaches the system when a secret of sops-nix uses it. Select a file,
then **Declare…** next to a key under **Not used by this system**. For a file
that sops-nix places as a whole (`.env`, `.ini` and binary files), select
**Declare File…**.

![The fields of a secret to declare](images/declare-secret.png)

| Field                       | Value                                                                        |
| --------------------------- | ---------------------------------------------------------------------------- |
| **For**                     | The system, or a Home Manager user who loads the sops-nix module             |
| **Name**                    | The name below `sops.secrets`. The file in `/run/secrets` gets the same name |
| **Owner**, **Group**        | Who the file belongs to. Without a choice this is root                       |
| **Mode**                    | The permissions, for example `0440` when the group has to read the secret    |
| **Path**                    | Where the secret appears, when a program needs it in a certain place         |
| **Restart when it changes** | Services that restart after a rebuild with another value                     |

**Stage** adds the secret to the staged changes. It reaches the system when you
apply them on the [Changes](applying.md) page.

**Declare All…** declares every unused key of the file at once, each with the
name of its key. Owner, group, mode and services then apply to all of them. If
one of the names is taken already, nothing is staged. Declare that key on its
own with another name.

- Secrets of Home Manager belong to the user, so they have no owner, group or
  services. This also applies when the target is a home on its own.
- DrakeFlake can only point to a file of the flake when the file it writes is
  inside the flake as well. Otherwise the secret is refused.
- A file whose name has a space or another character that a path in Nix cannot
  hold is refused. Rename the file.
- Nix does not see a file that is **not in git**, so the build fails until you
  add it. The sheet warns about such a file. A file you add in DrakeFlake is
  part of the next automatic commit, if DrakeFlake was not closed in between.

**Remove** takes a secret out again. It is only offered for secrets DrakeFlake
wrote. Secrets of your own configuration have to be removed there.

## Use a secret

**Use in an Option…** next to a secret sets an option to its path. The list has
the options of the host named `passwordFile`, `environmentFile`, `tokenFile`,
`credentialsFile` and `hashedPasswordFile`. The other way around, the page of
such an option has **Use a Secret…**.

The option is set to `config.sops.secrets."<name>".path`, so the secret itself
never ends up in the Nix store. The service must be able to read the file. If it
does not run as root, declare the secret with the user of the service as the
owner.

For the password of a user, choose `users.users.<name>.hashedPasswordFile`.

> **Warning:** The secret must hold a hash made with `mkpasswd`, not the
> password itself. DrakeFlake does not decrypt the file and cannot check this.
> With `users.mutableUsers = false` and a wrong value, the user cannot log in
> with a password.

For this option, DrakeFlake also sets `neededForUsers` and takes back an owner,
group and mode it has set, because sops-nix refuses them for such a secret. If
the owner is set in your own configuration, remove it there first.

Secrets of a Home Manager user cannot be used for options of the system. For a
home on its own, **Use in an Option…** and **Use a Secret…** do not appear.

## Add sops-nix

If the host does not load the sops-nix module, the page says so. **Add Input…**
opens [Add Input](inputs.md#add-an-input) with the address of sops-nix filled
in. Choose its module there and apply the change. The page offers to declare
secrets after that.

## agenix

Only sops is supported. On a host with agenix and without sops-nix, the page
says so and does not list the secrets.
