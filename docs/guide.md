# Platform API integration guide

## Configuration endpoint

The standard host mounts the plugin under `/api/v1`. Example queries (replace the origin with your running product):

```sh
curl http://localhost:3000/api/v1/config
curl http://localhost:3000/api/v1/schema
```

`GET /config` returns JSON with these camelCase fields:

| Field | Source |
| --- | --- |
| `linkCheck` | Effective link-check service flag |
| `demo` | Platform demo-data mode |
| `version` | ProductInfo.version, or this plugin's package version if ProductInfo is absent |
| `instructionsUrl` | Nonblank settings snapshot value, then INSTRUCTIONS_URL environment fallback |
| `supportEmail` | Nonblank settings snapshot value, then SUPPORT_EMAIL environment fallback |
| `supportPhone` | Trimmed settings snapshot value |
| `supportExt` | Trimmed settings snapshot value |
| `plugins` | IDs of enabled plugins |

The route reads the current settings registry snapshot, not a separate database query. If the settings plugin is disabled, defaults are used. There are no shared default URLs or support contacts; blank strings mean unavailable. The plugin does not return the full settings object and has no dedicated database migrations. Keep secrets out of public support/contact configuration; the response is intended for frontend discovery.

Use this endpoint to display routes/features only when their plugin ID is present. Hiding a menu item is not access control. Each backend handler must independently enforce its permissions.

## Product schema

`GET /schema` returns the `ObjectSchema` registered by your application's `Product::schema()`; the standard host registers it during startup. The endpoint remains available even when [svod-plugin-catalog](https://github.com/svod-platform/svod-plugin-catalog) is disabled; it returns 404 if no schema is registered. It does not retrieve catalog records.

For example, your product implementation may return this schema:

```rust
use svod_kernel::domain::schema::{
    FieldDescriptor, FieldKind, GroupDescriptor, ObjectSchema, ObjectTypeDescriptor,
};

fn schema() -> ObjectSchema {
    ObjectSchema {
        product: "example",
        object_types: vec![ObjectTypeDescriptor {
            id: "document",
            label_en: "Document",
            label_ru: "Документ",
            code_prefix: "DOC",
        }],
        groups: vec![GroupDescriptor {
            id: "main",
            label_en: "Details",
            label_ru: "Данные",
        }],
        fields: vec![
            FieldDescriptor::new("title", FieldKind::Text, "main")
                .label_en("Title")
                .label("Название")
                .required_for(&["document"])
                .translatable(),
        ],
    }
}
```

The schema contains `product`, `objectTypes`, `groups` and `fields`; field descriptors expose name, kind, group, requiredFor, onlyFor, translatable, labelRu, labelEn and owner, with optional enumOptions, referenceKind and refsObjects. Use the canonical field names for form data. The product's schema and role model are separate contracts: exposing a schema does not authorize users to read or edit values.

For the generated API definitions see [src/openapi.rs](../src/openapi.rs), [src/config.rs](../src/config.rs) and [src/schema.rs](../src/schema.rs). The standard CI runs formatting, Clippy and tests; no external database is needed for these static endpoint handlers themselves.
