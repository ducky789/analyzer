### How to use 
Execute the command with the project path to see the language percentage and number of lines of code for that project.

```sh
cargo run ~/Desktop/hoge_project
```

Language detection is delegated to [GitHub Linguist](https://github.com/github-linguist/linguist),
so the result is the same as the language bar on GitHub. This means:

- `github-linguist` must be installed (the Nix package bundles it). Set `ANALYZER_LINGUIST`
  to use a specific executable.
- The target must be the root of a git repository. Only committed files (`HEAD`) are analyzed,
  and vendored, generated and documentation files as well as `.gitattributes` overrides are
  handled exactly like on GitHub.
- Percentages are based on bytes, like on GitHub. Line counts are read from the working tree.

Language colors are generated from Linguist's `languages.yml`:

```sh
scripts/gen_colors.py path/to/linguist/languages.yml > src/colors.rs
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
