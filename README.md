# xoxno-health-check

A demo integrator contract. It calls XOXNO lending's controller through
`stellar_registry::import_contract!(env, "xoxno/controller")`, with no hand-written
client and no hard-coded address. It's tested with `register_import!`, against both the
real controller Wasm and a native mock.

It currently resolves against a testnet dry-run registry, not the public one:

```bash
export STELLAR_NETWORK=testnet
export STELLAR_REGISTRY_CONTRACT_ID=CC26C2PEXKLYI2Z5ZX3WMMERJ6XZPF4D2C4VNSFW2EYYRKPRZFWOYUJ6
cargo test
stellar contract build
```

## Upgrades

The contract is upgradable by its admin. It's registered on testnet as
`unverified/xoxno-health-check` (`CBGLGTWTJHPC6BCXLTWTABOR67MTXHFDZTBOE337Q36QMBQJBBIY7MYI`),
and the [Upgrade](.github/workflows/upgrade.yml) workflow moves it to a published version
with [`registry-upgrade`](https://github.com/stellar-registry/actions#registry-upgradeyml).
Run it by hand from the Actions tab. It runs in the `testnet-upgrade` environment, which holds
the admin's key as `UPGRADE_SECRET_KEY`.

To ship a new version, bump `version` in `Cargo.toml`, then build and publish it:

```bash
stellar contract build --meta binver=<version>
STELLAR_REGISTRY_CONTRACT_ID= stellar registry publish \
  --wasm target/wasm32v1-none/release/xoxno_health_check.wasm \
  --wasm-name unverified/xoxno-health-check
```
