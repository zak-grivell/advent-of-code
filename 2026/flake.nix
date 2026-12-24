{
  description = "OCaml development shell for Advent of Code 2026";

  inputs.nixpkgs.url = "github:NixOS/nixpkgs/nixpkgs-unstable";

  outputs = { nixpkgs, ... }: {
    devShells = nixpkgs.lib.genAttrs [
      "x86_64-linux"
      "aarch64-linux"
      "x86_64-darwin"
      "aarch64-darwin"
    ] (system:
      let
        pkgs = nixpkgs.legacyPackages.${system};
      in
      {
        default = pkgs.mkShell {
          packages = with pkgs.ocamlPackages; [
            ocaml
            dune_3
            ocaml-lsp
            ocamlformat
            utop
          ];
        };
      });
  };
}
