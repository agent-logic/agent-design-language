# Reproduce the diagram

Download the two official icon ZIP URLs in ICON_PROVENANCE.json and verify their SHA256 values. Run:

```sh
cargo run --locked --manifest-path tools/public_contracts/Cargo.toml --bin adl-public-contracts -- gcp-diagram --core-icons /path/to/core-products-icons.zip --legacy-icons /path/to/google-cloud-legacy-icons.zip
rsvg-convert GCP_ARCHITECTURE.svg -o GCP_ARCHITECTURE.png
```

Run Cargo from the repository root; the renderer writes into this document's directory by default, or use `--out DIRECTORY`. Run `rsvg-convert` from that output directory. Rust/Cargo, native `/usr/bin/unzip` (macOS/Linux), and librsvg `rsvg-convert` are required. The renderer checks whole archive and icon hashes against `ICON_PROVENANCE.json` before writing output. The readable `GCP_ARCHITECTURE.template.svg` retains layout with explicit icon placeholders; icons are embedded unchanged. New icon archives require reviewed provenance changes. Region/zones/project/compute and database status are proposals described in PLAN.md. Visual QA checks three environments, two zones, regional NAT/subnet semantics and readable labels. Worker egress and API service connections are summarized by labels rather than separately arrowed.
