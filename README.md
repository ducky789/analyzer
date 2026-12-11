### How to use 
Execute the command with the project path to see the language percentage and number of lines of code for that project.

```sh
cargo run ~/Desktop/hoge_project
```

### Nix

Run without installing:

```sh
nix run github:ducky789/analyzer -- ~/Desktop/hoge_project
```

### NixOS

Add the flake as an input and enable the module:

```nix
{
  inputs.analyzer.url = "github:ducky789/analyzer";

  outputs = { nixpkgs, analyzer, ... }: {
    nixosConfigurations.myhost = nixpkgs.lib.nixosSystem {
      modules = [
        analyzer.nixosModules.default
        { programs.analyzer.enable = true; }
      ];
    };
  };
}
```

Alternatively, use the overlay (`analyzer.overlays.default`) and add `pkgs.analyzer`
to `environment.systemPackages`, or reference
`analyzer.packages.${system}.default` directly.
