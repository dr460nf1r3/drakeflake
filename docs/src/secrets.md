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

Select **New File** and enter a path inside the flake, for example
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

Select a file to see its secrets, each with the key in the file and the path on
the system.

| Mark                        | Meaning                                                                   |
| --------------------------- | ------------------------------------------------------------------------- |
| **not in the file**         | The configuration asks for a key the file does not have. Activation fails |
| **Not used by this system** | No secret of this host uses the key. Another host still can               |
| **Can be decrypted by**     | The public keys the file is encrypted for                                 |

sops-nix ignores the key of a secret with the format `dotenv`, `ini` or `binary`
and places the whole file, so the first two marks do not appear for it.

**Update Recipients** encrypts the file again for the keys that `.sops.yaml`
lists now, for example after you added a host. sops shows the difference and
asks before it writes. The button is disabled when there is no `.sops.yaml`.

The page does not declare secrets. Add them to your configuration under
`sops.secrets`.
