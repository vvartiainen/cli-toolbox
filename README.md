# cli-toolbox

Small Rust CLI for a few daily workflow helpers.

Command parsing and help output are handled with [clap](https://github.com/clap-rs/clap). Interactive selection uses [fzf](https://github.com/junegunn/fzf) when it is on PATH, and a built-in [ratatui](https://github.com/ratatui/ratatui) picker otherwise.

## Requirements

- Rust
- `fzf` for interactive selection (optional; a built-in picker is used if it is missing)
- `kitty` for Kitty-specific commands
- `aws` for AWS helpers
- `az` (Azure CLI) for Azure helpers
- `just` for development

AWS profile, Azure subscription, Kitty session, and SSH host selection run an interactive terminal UI. Those commands need a TTY.

## Commands

| Command | What it does |
| --- | --- |
| `tui` | Interactive launcher for AWS, Azure, Kitty, and SSH. See [docs/tui.md](docs/tui.md). |
| `aws profile` | Pick an AWS profile, log in to AWS SSO if needed, and print the `AWS_PROFILE` export. |
| `azure login\|logout\|subscription\|status` | Log in to the Azure CLI (`--force` after PIM activation), log out, pick a subscription (`az account set` plus `AZURE_SUBSCRIPTION_ID`/`ARM_*` exports), or show the current session. Alias `az`. |
| `kitty select-session` | Choose a `*.kitty-session` file from your home directory and switch Kitty to it. |
| `ssh connect` | Choose an SSH host from your config and connect to it with Kitty's SSH kitten. |
| `completion` | Print a shell completion script. |

Running `cli-toolbox` without arguments prints help.

Use `aws profile` via `eval` so the export is applied in your current shell:

```sh
eval "$(cli-toolbox aws profile)"
```

Azure works the same way. Set `AZURE_TENANT_ID` in your shell profile to log in to
that tenant by default (`--tenant` overrides it); without it, `az login` uses your
home tenant.

```sh
export AZURE_TENANT_ID=<tenant-id>
eval "$(cli-toolbox azure subscription)"
cli-toolbox azure login --force   # after activating a PIM role
eval "$(cli-toolbox azure logout)"
```

## Completions

Generate a completion script for your shell and source it:

```sh
# bash
source <(cli-toolbox completion -c bash)

# zsh
source <(cli-toolbox completion -c zsh)

# fish
cli-toolbox completion -c fish | source
```

`cli-toolbox completion` with no arguments prints the command for your current login shell.

If you install `cli-toolbox` from the Nix flake, bash, zsh, and fish completions are installed with the package.

## Development

Enter the Nix development shell for the Rust toolchain, language server,
formatter, linter, debugger, and tools for editing the flake:

```sh
nix develop
```

To test the separately installed Nix-managed Neovim with this project's tools:

```sh
nix develop --command nvim-nix src/main.rs
```

The shell supplies `rust-analyzer`, `rustfmt`, Clippy, `lldb-dap`, `nil`,
`nixfmt`, and `statix`; Neovim itself stays in your user environment. In the
editor, check `:LspInfo`, `:ConformInfo`, and `:lua print(vim.fn.exepath("rust-analyzer"))`.
Open a Rust file to test completion and diagnostics, save to test formatting,
and use `<leader>dr` to select a Rust debug target.

```sh
just          # list recipes
just build
just test
just fmt
./bin/cli-toolbox <arguments>   # run the built binary
```

## Documentation

- [docs/tui.md](docs/tui.md): the interactive launcher, its keys and the `--print-shell` hook
- [docs/nix.md](docs/nix.md): consuming the package from a Nix flake / `nix-darwin`
