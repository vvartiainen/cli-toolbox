# Interactive launcher (`tui`)

```sh
cli-toolbox tui
```

Select AWS profiles and Azure subscriptions, manage your Azure login, switch Kitty
sessions, or connect to SSH hosts.

The launcher opens in a compact panel below your prompt instead of taking over the
whole screen. It always uses ratatui, whether or not `fzf` is installed. It draws on
stderr and requires stdin, stdout, and stderr to be terminals. SSH, AWS SSO and Azure
login temporarily take over the terminal; the launcher resumes when they finish.

## Keys

Use **AWS** (`a`) for profiles, **Azure** (`z`) for subscriptions and account
actions, and **Terminal** (`t`) for Kitty sessions and SSH.

| Key | Action |
| --- | --- |
| `a` / `z` / `t` | Switch to a tab |
| `[` / `]`, Left/Right, Tab, `h`/`l` | Previous / next tab |
| `1` / `2` | Run that action directly, e.g. `t` `2` |
| Up/Down, `j`/`k`, Ctrl-P/Ctrl-N | Move |
| PageUp/PageDown, Home/End | Page, first, last |
| `/` | Search actions across all tabs |
| F1 / `?` | Show keys for the current screen |
| `q`, Esc | Exit (Ctrl-C exits at any point) |

In resource lists (profiles, subscriptions, hosts, sessions), type to filter. Backspace
edits the query and Ctrl-U clears it. F5 refreshes the list and Esc goes back.

## Applying shell environment changes

The launcher shows bash and zsh commands for updating your shell environment.
With `--print-shell`, selecting an AWS profile or Azure subscription, or logging
out of Azure, exits the launcher and writes the command to stdout for your shell
to apply.

```sh
# ~/.zshrc or ~/.bashrc
ct() { local cmd; cmd="$(cli-toolbox tui --print-shell)" || return; [ -n "$cmd" ] && eval "$cmd"; }
```

Only pass `tui --print-shell` output to `eval`; plain `tui` never prints commands.
