# svod-plugin-platform-api

Expose the public, effective client configuration and the product's object schema through a pair of shared endpoints. Use them to let a frontend discover enabled module IDs and render schema-defined forms rather than hardcoding product capabilities and fields.

## Integrate

Register in the product's `plugins()` list:

```rust
Box::new(svod_plugin_platform_api::PlatformApiPlugin),
```

Manifest ID `platform-api`, kernel 0.4; no required plugin dependencies or service ports. The standard SVOD host provides product information and the object schema.

| Route | Purpose |
| --- | --- |
| GET `/api/v1/config` | Public feature flags, product version, support contacts, enabled plugins |
| GET `/api/v1/schema` | The registered product schema; independent of the catalog plugin |

See the [client and integration guide](docs/guide.md) for fields, configuration precedence, schema setup and HTTP examples.

## Build from source

Use stable Rust (edition 2024). On Debian/Ubuntu install native prerequisites with `sudo apt-get install libpq-dev`. Cargo uses sibling path dependencies, including optional dependencies of transitive manifests. Check out a mutually compatible set of SVOD revisions in the same parent directory:

```sh
for repo in svod-kernel svod-tracing svod-plugin-platform-api; do
  git clone "https://github.com/svod-platform/$repo.git"
done
cd svod-plugin-platform-api
cargo test
```

Add the crate to a sibling product checkout:

```toml
svod-plugin-platform-api = { version = "0.4", path = "../svod-plugin-platform-api" }
```

See the [SVOD platform overview](https://github.com/svod-platform) for the architecture and other modules.

See the [SVOD workspace setup and dependency map](https://github.com/svod-platform/.github/blob/main/docs/workspace.md) for the full source checkout.

## License

Licensed under the [Apache License 2.0](LICENSE). See [NOTICE](NOTICE) for attribution.

Applications built on SVOD may optionally include the attribution **Powered by SVOD**.
