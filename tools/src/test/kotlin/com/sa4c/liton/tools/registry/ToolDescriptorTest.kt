package com.sa4c.liton.tools.registry

import com.sa4c.liton.tools.registry.TestSupport.assertError
import com.sa4c.liton.tools.registry.TestSupport.at
import com.sa4c.liton.tools.registry.TestSupport.errorsOf
import com.sa4c.liton.tools.registry.TestSupport.parse
import com.sa4c.liton.tools.registry.TestSupport.validMap
import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertIs
import kotlin.test.assertTrue

@Suppress("UNCHECKED_CAST")
class ToolDescriptorTest {

    @Test fun `valid descriptor parses into all 13 contract fields`() {
        val r = parse(validMap())
        assertIs<ParseResult.Success>(r)
        val d = r.descriptor
        assertEquals("network.ping", d.id)
        assertEquals("Ping", d.displayName)
        assertTrue(d.description.isNotBlank())
        assertEquals("0.1.0", d.version)
        assertEquals(ToolCategory.NETWORK, d.category)
        assertEquals(RuntimeKind.NATIVE_SHELL, d.requiredEnvironment.runtime)
        assertEquals(listOf(ToolPermission.NETWORK_ACCESS), d.requiredPermissions)
        assertEquals(listOf("host", "count"), d.inputSchema.parameters.map { it.name })
        assertEquals(true, d.inputSchema.parameters[0].required)
        assertEquals(4L, d.inputSchema.parameters[1].default)
        assertEquals(EntryType.CLI, d.entryPoint.type)
        assertEquals(listOf("-c", "\${input.count}", "\${input.host}"), d.entryPoint.args)
        assertEquals(OutputFormat.LINES, d.outputFormat)
        assertEquals(2, d.errorFormat.codes.size)
        assertEquals(CancelMode.PROCESS_KILL, d.cancellation.mode)
        assertEquals(CoverageLevel.NONE, d.testCoverage.level)
    }

    @Test fun `every one of the 13 contract fields is required`() {
        assertEquals(13, CONTRACT_FIELDS.size)
        for (field in CONTRACT_FIELDS) {
            val m = validMap(); m.remove(field)
            assertError(errorsOf(m), field, "required")
        }
        val m = validMap(); m.remove("schemaVersion")
        assertError(errorsOf(m), "schemaVersion", "required")
    }

    @Test fun `wrong types are reported with the field path`() {
        val cases: List<Pair<String, (MutableMap<String, Any?>) -> Unit>> = listOf(
            "id" to { m -> m["id"] = 5L }, "displayName" to { m -> m["displayName"] = true },
            "description" to { m -> m["description"] = listOf<Any?>() }, "version" to { m -> m["version"] = 1L },
            "category" to { m -> m["category"] = 3L }, "requiredEnvironment" to { m -> m["requiredEnvironment"] = "x" },
            "requiredPermissions" to { m -> m["requiredPermissions"] = "network.access" },
            "inputSchema" to { m -> m["inputSchema"] = listOf<Any?>() }, "entryPoint" to { m -> m["entryPoint"] = "ping" },
            "outputFormat" to { m -> m["outputFormat"] = 1L }, "errorFormat" to { m -> m["errorFormat"] = "x" },
            "cancellation" to { m -> m["cancellation"] = 1L }, "testCoverage" to { m -> m["testCoverage"] = "none" },
        )
        for ((field, mutate) in cases) {
            val m = validMap(); mutate(m)
            assertError(errorsOf(m), field, "type")
        }
    }

    @Test fun `id rules`() {
        for (bad in listOf("Ping", "ping", "network.", "network.Ping", "NETWORK.ping", "network..ping", "net work.ping", "network.${"x".repeat(40)}")) {
            val m = validMap(); m["id"] = bad
            assertError(errorsOf(m), "id")
        }
        val m = validMap(); m["id"] = "files.ping"           // prefix must match category
        assertError(errorsOf(m), "id", "constraint")
    }

    @Test fun `version must be semver`() {
        for (bad in listOf("1", "1.0", "01.0.0", "1.0.0.0", "v1.0.0", "1.0.0-", "")) {
            val m = validMap(); m["version"] = bad
            assertError(errorsOf(m), "version")
        }
        for (good in listOf("0.0.1", "1.2.3", "10.20.30-beta.1")) {
            val m = validMap(); m["version"] = good
            assertIs<ParseResult.Success>(parse(m), good)
        }
    }

    @Test fun `unknown category output format and permission are rejected`() {
        var m = validMap(); m["category"] = "hacking"; assertError(errorsOf(m), "category", "invalid_value")
        m = validMap(); m["outputFormat"] = "xml"; assertError(errorsOf(m), "outputFormat", "invalid_value")
        m = validMap(); m["requiredPermissions"] = listOf("network.access", "camera"); assertError(errorsOf(m), "requiredPermissions[1]", "invalid_value")
    }

    @Test fun `duplicate permissions and network tool without network permission`() {
        var m = validMap(); m["requiredPermissions"] = listOf("network.access", "network.access"); assertError(errorsOf(m), "requiredPermissions", "duplicate")
        m = validMap(); m["requiredPermissions"] = listOf<Any?>(); assertError(errorsOf(m), "requiredPermissions", "constraint")
    }

    @Test fun `environment rules`() {
        var m = validMap(); at(m, "requiredEnvironment")["distros"] = listOf("debian")
        assertError(errorsOf(m), "requiredEnvironment.distros", "constraint")          // distros need proot-linux
        m = validMap(); at(m, "requiredEnvironment")["runtime"] = "proot-linux"; at(m, "requiredEnvironment")["distros"] = listOf("windows")
        assertError(errorsOf(m), "requiredEnvironment.distros[0]", "invalid_value")
        m = validMap(); at(m, "requiredEnvironment")["minSdk"] = 10L
        assertError(errorsOf(m), "requiredEnvironment.minSdk", "invalid_value")
        m = validMap(); at(m, "requiredEnvironment")["runtime"] = "dos"
        assertError(errorsOf(m), "requiredEnvironment.runtime", "invalid_value")
    }

    @Test fun `input schema rules`() {
        var m = validMap(); at(m, "inputSchema")["type"] = "array"; assertError(errorsOf(m), "inputSchema.type", "invalid_value")
        m = validMap(); at(m, "inputSchema")["required"] = listOf("nope"); assertError(errorsOf(m), "inputSchema.required", "unknown_reference")
        m = validMap(); at(m, "inputSchema", "properties", "host")["type"] = "blob"; assertError(errorsOf(m), "inputSchema.properties.host.type", "invalid_value")
        m = validMap(); at(m, "inputSchema", "properties", "count")["default"] = "four"; assertError(errorsOf(m), "inputSchema.properties.count.default", "invalid_value")
        m = validMap(); at(m, "inputSchema", "properties", "host")["default"] = "x"; assertError(errorsOf(m), "inputSchema.properties.host.default", "constraint")
        m = validMap(); at(m, "inputSchema", "properties", "host")["enum"] = listOf("a", "a"); assertError(errorsOf(m), "inputSchema.properties.host.enum", "duplicate")
        m = validMap(); at(m, "inputSchema", "properties", "count")["enum"] = listOf("1"); assertError(errorsOf(m), "inputSchema.properties.count.enum", "constraint")
        m = validMap(); at(m, "inputSchema", "properties")["Bad Name"] = mutableMapOf<String, Any?>("type" to "string", "description" to "x")
        assertError(errorsOf(m), "inputSchema.properties.Bad Name")
        m = validMap(); at(m, "inputSchema", "properties", "host")["extra"] = 1L; assertError(errorsOf(m), "inputSchema.properties.host.extra", "unknown_field")
    }

    @Test fun `cli entry point is shell-safe`() {
        for (bad in listOf("ping; rm -rf /", "pi ng", "\$(id)", "../ping", "a/../b", "`id`", "ping|cat", "ping&", "ping>out", "")) {
            val m = validMap(); at(m, "entryPoint")["target"] = bad
            assertError(errorsOf(m), "entryPoint.target")
        }
        var m = validMap(); at(m, "entryPoint")["args"] = listOf("\$HOME"); assertError(errorsOf(m), "entryPoint.args[0]", "invalid_value")
        m = validMap(); at(m, "entryPoint")["args"] = listOf("\$(id)"); assertError(errorsOf(m), "entryPoint.args[0]", "invalid_value")
        m = validMap(); at(m, "entryPoint")["args"] = listOf("`id`"); assertError(errorsOf(m), "entryPoint.args[0]", "invalid_value")
        m = validMap(); at(m, "entryPoint")["args"] = listOf("\${input.nothere}"); assertError(errorsOf(m), "entryPoint.args[0]", "unknown_reference")
        m = validMap(); at(m, "entryPoint")["packages"] = listOf("Bad Pkg"); assertError(errorsOf(m), "entryPoint.packages", "invalid_value")
        m = validMap(); at(m, "entryPoint")["type"] = "bash"; assertError(errorsOf(m), "entryPoint.type", "invalid_value")
    }

    @Test fun `kotlin entry point rules`() {
        val m = TestSupport.deepCopy(MiniJson.parse(TestSupport.resourceText("examples/system.info.json"))) as MutableMap<String, Any?>
        assertIs<ParseResult.Success>(parse(m))
        at(m, "entryPoint")["target"] = "not a class"; assertError(errorsOf(m), "entryPoint.target", "invalid_value")
        at(m, "entryPoint")["target"] = "com.sa4c.liton.tools.system.SystemInfoTool"; at(m, "entryPoint")["args"] = listOf("x")
        assertError(errorsOf(m), "entryPoint.args", "constraint")
    }

    @Test fun `error format rules`() {
        var m = validMap(); at(m, "errorFormat")["codes"] = listOf(mutableMapOf<String, Any?>("code" to "bad code", "description" to "x"))
        assertError(errorsOf(m), "errorFormat.codes[0].code", "invalid_value")
        m = validMap(); at(m, "errorFormat")["codes"] = listOf(
            mutableMapOf<String, Any?>("code" to "SAME_CODE", "description" to "a"), mutableMapOf<String, Any?>("code" to "SAME_CODE", "description" to "b"))
        assertError(errorsOf(m), "errorFormat.codes", "duplicate")
        m = validMap(); at(m, "errorFormat")["codes"] = listOf(mutableMapOf<String, Any?>("code" to "SOME_CODE"))
        assertError(errorsOf(m), "errorFormat.codes[0].description", "required")
        m = validMap(); at(m, "errorFormat")["codes"] = listOf<Any?>()
        assertIs<ParseResult.Success>(parse(m))   // an empty list is allowed; the manager adds standard codes
    }

    @Test fun `cancellation consistency`() {
        var m = validMap(); at(m, "cancellation")["supported"] = false; assertError(errorsOf(m), "cancellation.mode", "constraint")
        m = validMap(); at(m, "cancellation")["mode"] = "none"; assertError(errorsOf(m), "cancellation.mode", "constraint")
        m = validMap(); at(m, "cancellation")["gracePeriodMs"] = 99999L; assertError(errorsOf(m), "cancellation.gracePeriodMs", "invalid_value")
        m = validMap(); at(m, "cancellation")["gracePeriodMs"] = "2s"; assertError(errorsOf(m), "cancellation.gracePeriodMs", "type")
        m = validMap(); at(m, "cancellation").remove("mode"); assertError(errorsOf(m), "cancellation.mode", "required")
        val k = TestSupport.deepCopy(MiniJson.parse(TestSupport.resourceText("examples/system.info.json"))) as MutableMap<String, Any?>
        at(k, "cancellation")["mode"] = "process-kill"; assertError(errorsOf(k), "cancellation.mode", "constraint")
    }

    @Test fun `test coverage consistency`() {
        var m = validMap(); at(m, "testCoverage")["level"] = "unit"; assertError(errorsOf(m), "testCoverage.tests", "constraint")
        m = validMap(); at(m, "testCoverage")["tests"] = listOf("PingToolTest"); assertError(errorsOf(m), "testCoverage.tests", "constraint")
        m = validMap(); at(m, "testCoverage")["level"] = "unit"; at(m, "testCoverage")["tests"] = listOf("PingToolTest", "PingToolTest")
        assertError(errorsOf(m), "testCoverage.tests", "duplicate")
        m = validMap(); at(m, "testCoverage")["level"] = "device"; at(m, "testCoverage")["tests"] = listOf("PingToolDeviceTest")
        assertIs<ParseResult.Success>(parse(m))
    }

    @Test fun `unknown top level fields and unsupported schema version are rejected`() {
        var m = validMap(); m["extra"] = "x"; assertError(errorsOf(m), "extra", "unknown_field")
        m = validMap(); m["schemaVersion"] = 2L; assertError(errorsOf(m), "schemaVersion", "unsupported")
        m = validMap(); m["schemaVersion"] = "1"; assertError(errorsOf(m), "schemaVersion", "type")
    }

    @Test fun `malformed input never throws`() {
        for (s in listOf("", "{", "[]", "null", "{\"id\":}", "{\"a\":1,}", "[1,2", "\"x\"", "{\"a\":1}{", "\u0000")) {
            val r = ToolDescriptorParser.parse(s)
            assertIs<ParseResult.Failure>(r, "input: $s")
        }
    }

    @Test fun `all errors are collected in one pass`() {
        val m = validMap(); m["id"] = 1L; m["category"] = "nope"; m["outputFormat"] = "xml"; m.remove("version")
        val paths = errorsOf(m).map { it.path }
        assertTrue(paths.containsAll(listOf("id", "category", "outputFormat", "version")), paths.toString())
    }

    @Test fun `parsed lists are not shared mutable state`() {
        val r = parse(validMap()) as ParseResult.Success
        assertEquals(r.descriptor, (parse(validMap()) as ParseResult.Success).descriptor)
    }
}
