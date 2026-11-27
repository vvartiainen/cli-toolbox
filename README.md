# cli-toolbox

Small Rust CLI for AWS profiles, Azure subscriptions, Kitty sessions, and SSH hosts.

See the [Nix guide](docs/nix.md) to run from a checkout or install the package from another flake.

Run interactive commands from a terminal. Standalone pickers use `fzf` when it is on
PATH and a built-in picker otherwise. Azure commands need `az`. AWS SSO profiles
need `aws`. Kitty session switching and SSH need `kitten` or `kitty` on PATH, and
session switching needs access to a running Kitty instance via remote control.

## Commands

| Command | What it does |
| --- | --- |
| `tui` | Open the [interactive launcher](docs/tui.md). |
| `aws profile` | Pick a profile from `~/.aws/config` or `~/.aws/credentials`, log in to AWS SSO if needed, and print the `AWS_PROFILE` export. |
| `azure login` | Log in when needed. Use `--force` after activating a PIM role. |
| `azure logout` | Log out, clear cached accounts, and print a command to unset the subscription variables. |
| `azure subscription` | Pick a subscription, set it with `az account set`, and print exports for `AZURE_SUBSCRIPTION_ID`, `ARM_SUBSCRIPTION_ID`, and `ARM_TENANT_ID`. |
| `azure status` | Show the current user, subscription, and token expiry. |
| `kitty select-session` | Choose a `~/*.kitty-session` file and switch Kitty to it. |
| `ssh connect` | Choose a host from `~/.ssh/config` and its includes, then connect with Kitty's SSH kitten. |
| `completion` | Show how to load shell completions or generate a script with `-c`. |

Running `cli-toolbox` without arguments prints help. `az` is an alias for `azure`.

Apply the AWS and Azure environment changes to your current shell in bash or zsh.

```sh
eval "$(cli-toolbox aws profile)"
eval "$(cli-toolbox azure subscription)"
eval "$(cli-toolbox azure logout)"
```

`azure login` and `azure subscription` accept `--tenant` and use
`AZURE_TENANT_ID` by default. For subscription selection, that tenant applies
to the initial login when no subscriptions are available.

## Completions

The Nix package includes bash, zsh, and fish completions. For a manual setup,
`cli-toolbox completion` prints a source command based on `$SHELL`. You can also
load the script directly.

```sh
# bash
source <(cli-toolbox completion -c bash)

# zsh
source <(cli-toolbox completion -c zsh)

# fish
cli-toolbox completion -c fish | source
```

## Development

Use `nix develop` or install a Rust toolchain with edition 2024 support,
`rustfmt`, Clippy, and `just`.

```sh
just build    # builds ./bin/cli-toolbox
just test
just fmt      # runs rustfmt and Clippy
```
