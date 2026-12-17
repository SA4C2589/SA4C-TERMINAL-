# tools/ — SA4C tools ecosystem

`:tools` is a **pure Kotlin/JVM Gradle module**. It has no dependency on the Android app module, Compose UI or the shell
layer, so its tests run without Robolectric.

Layout (current: TOOLS-T01)

| Path | Purpose |
|---|---|
| `src/main/kotlin/com/sa4c/liton/tools/registry/` | `ToolDescriptor` model, `MiniJson`, `ToolDescriptorParser`, `ToolDescriptorValidator` |
| `registry/schema/tool-descriptor.schema.json` | JSON Schema of a descriptor (kept in sync with the Kotlin model by tests) |
| `registry/descriptors/` | the real registry (`index.json` lists registered tools; empty until tools exist) |
| `registry/examples/` | descriptors of *planned* tools, used as test fixtures — **not registered tools** |
| `src/test/kotlin/...` | unit tests |
| `docs/TOOL-DESCRIPTOR.md` | the integration contract (13 fields) |
| `docs/TOOLS-T01-HANDOFF.md` | how to register the module, verification status, ledger text |

Later tasks add `core/` (ToolManager, lifecycle, permissions), then concrete tools — each only through the registry.
