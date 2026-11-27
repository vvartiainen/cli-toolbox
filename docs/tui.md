# Interactive launcher (`tui`)

```sh
cli-toolbox tui
```

The launcher draws a panel below your prompt on stderr. Stdin and stderr must
be terminals. Stdout must also be a terminal unless you use `--print-shell`.

## Keys

Use **AWS** (`a`) for profiles, **Azure** (`z`) for subscriptions and account
actions, and **Terminal** (`t`) for Kitty sessions and SSH. If no Azure
subscriptions appear, use **Azure → Account → Log in**, then reopen the
subscription list.

| Key | Action |
| --- | --- |
| `a` / `z` / `t` | Switch to a tab |
| `[` / `]` or Left / Right | Previous or next tab |
| `1` / `2` | Open the numbered action in the current tab |
| `/` | Search actions across all tabs |
| Up / Down | Move through the list |
| Enter | Confirm the selection |
| F1 / `?` | Show keys for the current screen |
| Esc | Go back or exit from the home screen |

Type in a picker to filter its entries. Backspace edits the query, Ctrl-U
clears it, and F5 refreshes the picker.

## Applying shell environment changes

Plain `tui` shows shell commands in the result panel. With `--print-shell`,
a successful AWS profile selection, Azure subscription selection, or Azure
logout exits the launcher and writes the command to stdout. Add this function
to bash or zsh to apply it when you run `ct`.

```sh
ct() {
  local cmd
  cmd="$(cli-toolbox tui --print-shell)" || return
  eval "$cmd"
}
```
