# Using `cli-toolbox` with Nix

Run `nix run` from a checkout. Pass CLI arguments after `--`, as in
`nix run . -- tui`.

## Install with Home Manager

Add the repository as an input to your flake.

```nix
inputs.cli-toolbox.url = "github:vvartiainen/cli-toolbox";
```

Pass your flake inputs to your Home Manager modules through
`extraSpecialArgs` if they are not already in scope. Add the package to a
Home Manager module.

```nix
{ pkgs, inputs, ... }:

{
  home.packages = [
    inputs.cli-toolbox.packages.${pkgs.stdenv.hostPlatform.system}.default
  ];
}
```

Apply your Home Manager configuration. For Home Manager integrated with
`nix-darwin`, use `darwin-rebuild switch --flake .#YOUR_HOSTNAME`. Install any
[runtime tools](../README.md) your commands need separately.
