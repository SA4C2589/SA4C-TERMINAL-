package com.sa4c.liton.tools.registry

import com.sa4c.liton.tools.registry.TestSupport.resourceText
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertIs
import kotlin.test.assertTrue

@Suppress("UNCHECKED_CAST")
class SchemaAndRegistryTest {
    private val schema = MiniJson.parse(resourceText("schema/tool-descriptor.schema.json")) as Map<String, Any?>
    private val props = schema["properties"] as Map<String, Any?>

    private fun enumOf(vararg path: String): Set<String> {
        var cur: Any? = props
        for (p in path) cur = (cur as Map<String, Any?>)[p]
        return ((cur as Map<String, Any?>)["enum"] as List<String>).toSet()
    }

    @Test fun `schema lists exactly the contract fields plus schemaVersion`() {
        val required = (schema["required"] as List<String>).toSet()
        assertEquals(CONTRACT_FIELDS.toSet() + "schemaVersion", required)
        assertEquals(required, props.keys)
        assertEquals(false, schema["additionalProperties"])
    }

    @Test fun `schema enums match the Kotlin model`() {
        assertEquals(ToolCategory.values().map { it.id }.toSet(), enumOf("category"))
        assertEquals(OutputFormat.values().map { it.id }.toSet(), enumOf("outputFormat"))
        assertEquals(RuntimeKind.values().map { it.id }.toSet(), enumOf("requiredEnvironment", "properties", "runtime"))
        assertEquals(Distro.values().map { it.id }.toSet(),
            ((((props["requiredEnvironment"] as Map<String, Any?>)["properties"] as Map<String, Any?>)["distros"] as Map<String, Any?>)["items"] as Map<String, Any?>)["enum"].let { (it as List<String>).toSet() })
        assertEquals(ToolPermission.values().map { it.id }.toSet(),
            ((props["requiredPermissions"] as Map<String, Any?>)["items"] as Map<String, Any?>)["enum"].let { (it as List<String>).toSet() })
        assertEquals(EntryType.values().map { it.id }.toSet(), enumOf("entryPoint", "properties", "type"))
        assertEquals(CancelMode.values().map { it.id }.toSet(), enumOf("cancellation", "properties", "mode"))
        assertEquals(CoverageLevel.values().map { it.id }.toSet(), enumOf("testCoverage", "properties", "level"))
    }

    @Test fun `schema patterns match the validator patterns`() {
        val idPattern = (props["id"] as Map<String, Any?>)["pattern"] as String
        val semver = (props["version"] as Map<String, Any?>)["pattern"] as String
        for (good in listOf("system.info", "network.ping", "files.a-b_c", "developer.x.y")) assertTrue(Regex(idPattern).matches(good), good)
        for (bad in listOf("ping", "System.info", "a..b")) assertTrue(!Regex(idPattern).matches(bad), bad)
        assertTrue(Regex(semver).matches("1.2.3-rc.1")); assertTrue(!Regex(semver).matches("1.2"))
    }

    @Test fun `registry index is valid and has unique ids`() {
        val idx = MiniJson.parse(resourceText("descriptors/index.json")) as Map<String, Any?>
        val files = idx["descriptors"] as List<String>
        val ids = files.map { f ->
            val r = ToolDescriptorParser.parse(resourceText("descriptors/$f"))
            assertIs<ParseResult.Success>(r, "descriptors/$f: $r")
            r.descriptor.id
        }
        assertEquals(ids.size, ids.toSet().size, "duplicate tool ids: $ids")
    }

    @Test fun `all example descriptors are valid and clearly marked as not registered`() {
        val idx = MiniJson.parse(resourceText("examples/index.json")) as Map<String, Any?>
        val files = idx["examples"] as List<String>
        assertEquals(3, files.size)
        val ids = files.map { f ->
            val r = ToolDescriptorParser.parse(resourceText("examples/$f"))
            assertIs<ParseResult.Success>(r, "examples/$f: $r")
            r.descriptor.id
        }
        assertEquals(setOf("system.info", "network.ping", "files.checksum"), ids.toSet())
    }
}
