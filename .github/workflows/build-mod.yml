name: Build mod
on: workflow_dispatch

jobs:
  build:
    runs-on: ubuntu-latest
    env:
      REV: f1bb66f353cf67f2aa4665293fc75c8d91186fc7
    steps:
      - uses: actions/checkout@v4
      - run: sudo apt-get update && sudo apt-get install -y libasound2-dev libudev-dev
      - run: rustup target add wasm32-unknown-unknown
      - run: cargo install --locked --git https://github.com/horizon-rust/horizon --rev "$REV" cargo-horizon-mod
      # Switch the template from a native mod to a sandboxed one
      - run: |
          awk '/^\[/{skip = ($0 ~ /^\[+native[].]/)} !skip' horizon-mod.toml > tmp && mv tmp horizon-mod.toml
          grep -q 'package.metadata.horizon' Cargo.toml || printf '\n[package.metadata.horizon]\nsdk = "%s"\n' "$REV" >> Cargo.toml
      - run: cargo horizon-mod build --wasm
      - uses: actions/upload-artifact@v4
        with:
          name: orbital-cannon
          path: target/horizon-mod/*.hmod
