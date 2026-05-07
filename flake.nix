{
  description = "Anonymous chat application with Rust, NATS, and PostgreSQL";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay.url = "github:oxalica/rust-overlay";
    flake-utils.url = "github:numtide/flake-utils";
  };

  outputs = { self, nixpkgs, rust-overlay, flake-utils }:
    flake-utils.lib.eachDefaultSystem (system:
      let
        overlays = [ (import rust-overlay) ];
        pkgs = import nixpkgs {
          inherit system overlays;
        };
        
        rustToolchain = pkgs.rust-bin.stable.latest.default.override {
          extensions = [ "rust-src" "rust-analyzer" "clippy"];
        };
      in
      {
        devShells.default = pkgs.mkShell {
          buildInputs = with pkgs; [
            # Rust toolchain
            rustToolchain
            cargo
            rustc
            
            # Build dependencies
            pkg-config
            openssl
            
            # Database
            postgresql_16
            
            # NATS
            nats-server
            natscli
            
            # Container tools
            docker
            docker-compose
            
            # Node.js for Tauri frontend
            nodejs_20
            
            # Development tools
            sqlx-cli
            just
            wasm-pack
          ];

          shellHook = ''
            echo "🦀 Rust Anonymous Chat Development Environment"
            echo "━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━"
            echo "Rust version: $(rustc --version)"
            echo "Cargo version: $(cargo --version)"
            echo ""
            echo "Available commands:"
            echo "  cargo build          - Build the project"
            echo "  cargo run --bin backend - Run backend server"
            echo "  docker-compose up    - Start infrastructure"
            echo "  nats-server          - Start NATS server"
            echo "  psql                 - PostgreSQL client"
            echo ""
            echo "Environment variables:"
            echo "  DATABASE_URL=postgresql://postgres:postgres@localhost:5432/anonim_chat"
            echo "  NATS_URL=nats://localhost:4222"
            
            export DATABASE_URL="postgresql://postgres:postgres@localhost:5432/anonim_chat"
            export NATS_URL="nats://localhost:4222"
            export RUST_LOG="info"
          '';

          RUST_SRC_PATH = "${rustToolchain}/lib/rustlib/src/rust/library";
        };

        packages  = {
          # Backend
          default = pkgs.rustPlatform.buildRustPackage {
            pname = "anonim-chat-backend";
            version = "0.1.0";
            src = ./.;
            
            cargoLock = {
              lockFile = ./Cargo.lock;
            };

            cargoBuildFlags = [ "-p" "backend" ];

            nativeBuildInputs = with pkgs; [
              pkg-config
            ];

            buildInputs = with pkgs; [
              openssl
            ];

            postInstall = ''
              mkdir -p $out/share
              cp -r backend/migrations $out/share/
            '';
          };
          
          # Frontend
          frontend = pkgs.stdenv.mkDerivation {
            pname = "anonim-chat-frontend";
            version = "0.1.0";
            src = ./.;
            
            nativeBuildInputs = with pkgs; [
              wasm-pack
              rustToolchain
              pkg-config
            ];

              buildInputs = with pkgs; [
              openssl
            ];
            
            buildPhase = ''
              cd frontend
              wasm-pack build --target web --out-dir pkg
            '';
            
            installPhase = ''
              mkdir -p $out/share/www
              cp index.html $out/share/www/
              cp -r pkg $out/share/www/
            '';
          };
        };
      }
    ) // {
      # NixOS module for production deployment
      nixosModules.default = import ./nixos-module.nix;
    };
}
