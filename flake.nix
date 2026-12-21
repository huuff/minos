{
  description = "Minos: Theseus, a thread and a minotaur. Bevy build environments.";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    rust-overlay = {
      url = "github:oxalica/rust-overlay";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { nixpkgs, rust-overlay, ... }:
    let
      system = "x86_64-linux";
      overlays = [ rust-overlay.overlays.default ];
      pkgs = import nixpkgs { inherit system overlays; };

      # One toolchain for every target the game ships on.
      rust = pkgs.rust-bin.stable.latest.default.override {
        extensions = [ "rust-src" ];
        targets = [
          "x86_64-pc-windows-gnu"
          "aarch64-linux-android"
          "armv7-linux-androideabi"
          "x86_64-linux-android"
          "wasm32-unknown-unknown"
        ];
      };

      # What Bevy links against, or opens at run time, on Linux.
      linuxLibs = with pkgs; [
        alsa-lib
        udev
        wayland
        libxkbcommon
        vulkan-loader
        libx11
        libxcursor
        libxi
        libxrandr
      ];

      mingw = pkgs.pkgsCross."mingw-msvcrt-x86_64";

      mingwBin = tool: "${mingw.stdenv.cc}/bin/x86_64-w64-mingw32-${tool}";

      base = {
        nativeBuildInputs = [
          rust
          pkgs.pkg-config
          pkgs.just
          # The browser build: wasm-bindgen writes the JavaScript that loads the
          # game, and must be the version of the wasm-bindgen crate in Cargo.toml.
          pkgs.wasm-bindgen-cli_0_2_130
          pkgs.binaryen
          # Writes them into one page (tools/web.py).
          pkgs.python3
        ];
        buildInputs = linuxLibs;
        LD_LIBRARY_PATH = pkgs.lib.makeLibraryPath linuxLibs;
        # Windows (.exe), cross-compiled with mingw. The compiler is named by
        # path rather than put on PATH, where it would take over Linux builds.
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_LINKER = mingwBin "gcc";
        CARGO_TARGET_X86_64_PC_WINDOWS_GNU_RUSTFLAGS =
          "-L native=${mingw.windows.pthreads}/lib -C dlltool=${mingwBin "dlltool"}";
        CC_x86_64_pc_windows_gnu = mingwBin "gcc";
        CXX_x86_64_pc_windows_gnu = mingwBin "g++";
        AR_x86_64_pc_windows_gnu = mingwBin "ar";
        # Compiles the icon into the .exe (build.rs).
        WINDRES_x86_64_pc_windows_gnu = mingwBin "windres";
      };
    in
    {
      # Linux, Windows and browser builds: loaded by direnv (.envrc), or `nix develop`
      devShells.${system} = {
        default = pkgs.mkShell base;

        # Android builds: `nix develop .#android`. Kept apart because it pulls in
        # the Android SDK and NDK, which are large and under Google's licence.
        android =
          let
            apkgs = import nixpkgs {
              inherit system overlays;
              config = {
                allowUnfree = true;
                android_sdk.accept_license = true;
              };
            };
            ndkVersion = "27.2.12479018";
            sdk = (apkgs.androidenv.composeAndroidPackages {
              platformVersions = [ "35" ];
              buildToolsVersions = [ "35.0.0" ];
              includeNDK = true;
              ndkVersions = [ ndkVersion ];
            }).androidsdk;
            sdkRoot = "${sdk}/libexec/android-sdk";
          in
          apkgs.mkShell (base // {
            nativeBuildInputs = base.nativeBuildInputs ++ [ sdk apkgs.jdk17 apkgs.cargo-apk ];
            ANDROID_HOME = sdkRoot;
            ANDROID_NDK_ROOT = "${sdkRoot}/ndk/${ndkVersion}";
            JAVA_HOME = "${apkgs.jdk17}";
          });
      };
    };
}
