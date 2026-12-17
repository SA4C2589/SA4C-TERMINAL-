# Tool descriptor contract (schemaVersion 1)

One JSON document per tool. Unknown fields are rejected. The Kotlin validator and the JSON Schema
(`registry/schema/tool-descriptor.schema.json`) describe the same contract; a test fails if they drift apart.

| # | Field | Rule |
|---|---|---|
| – | `schemaVersion` | must be `1` |
| 1 | `id` | `<category>.<name>[.<sub>…]`, lowercase letters/digits/`_`/`-`, ≤ 64 chars, must start with its category prefix |
| 2 | `displayName` | 1–64 printable characters |
| 3 | `description` | 1–500 characters |
| 4 | `version` | semantic version `MAJOR.MINOR.PATCH[-pre]` |
| 5 | `category` | `system` `files` `network` `developer` `packages` `environment` `utilities` |
| 6 | `requiredEnvironment` | `{ runtime: any\|android-app\|native-shell\|proot-linux, distros?: [alpine,debian,ubuntu,kali] (only with proot-linux), minSdk?: 24..100 }` |
| 7 | `requiredPermissions` | closed set: `storage.read` `storage.write` `network.access` `process.read` `environment.read` `environment.modify` `usb` `sensors` `root`; no duplicates; `network` tools must declare `network.access`; unknown permission ⇒ rejected |
| 8 | `inputSchema` | `{ type:"object", properties:{ name:{type:string\|integer\|number\|boolean, description, enum?, default?} }, required?:[…] }`; ≤ 32 params; `required` must exist in `properties`; a required param has no default; `enum` only for strings |
| 9 | `entryPoint` | `kotlin`: `target` = fully-qualified class implementing the Tool interface (added in a later task). `cli`: `target` = bare command/path (letters, digits, `. _ + - /`; no spaces, no `..`), `args` = argv list run **without a shell**, `$` allowed only as `${input.<param>}` placeholders that exist in `inputSchema`; `packages` = packages installed through `sa` |
| 10 | `outputFormat` | `text` `json` `lines` `file` |
| 11 | `errorFormat` | `{ codes:[{code:^[A-Z][A-Z0-9_]{2,40}$, description}] }`, unique codes (the Tool Manager adds standard codes such as timeout/cancelled/permission-denied) |
| 12 | `cancellation` | `{ supported, mode: none\|cooperative\|process-kill, gracePeriodMs: 0..60000 }`; `supported=false ⇔ mode=none`; `process-kill` only for `cli` |
| 13 | `testCoverage` | `{ level: none\|unit\|integration\|device, tests:[refs] }`; `level=none ⇔ tests empty` |

Honesty rule: `testCoverage.level` may only claim `device` after the tool really passed a physical-device test.

Not in T01 (documented limitations): array/object parameters, output schemas, tool execution, the Tool interface, the Tool Manager.
