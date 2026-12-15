package com.example.tools

import java.io.File
import java.nio.file.Files
import org.junit.Assert.*
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner

@RunWith(RobolectricTestRunner::class)
class ToolManagerTest {
  private val registry = """
    {"schema_version":1,"registry_version":"1.0.0","tools":[{
      "id":"sa4c.test.echo","name":"Echo","description":"test tool","version":"1.0.0",
      "category":"test","entrypoint":"test/echo.sh",
      "execution":{"interface":"posix-shell","command":"sh"},
      "requirements":[{"type":"command","name":"sh","minimum_version":null}],
      "permissions":{"network":"none","filesystem":"read-only","elevation":"never"},
      "status":{"distribution":"repository","integration":"standalone","test_status":"not-run"}
    }]}
  """.trimIndent()

  private fun manager(root: File, available: (String) -> Boolean = { true },
    allowed: Boolean = true, runner: ToolCommandRunner = ToolCommandRunner { _, _ ->
      ToolExecutionResult(true, 0, "ok")
    }) = ToolManager(registry, root, available, ToolPermissionGate { allowed }, runner)

  @Test fun parsesAndListsRegistry() {
    val parsed = ToolRegistryParser.parse(registry)
    assertEquals(1, parsed.tools.size)
    assertEquals("sa4c.test.echo", parsed.tools.single().id)
  }

  @Test fun rejectsDuplicateIds() {
    val item = registry.substringAfter("\"tools\":[", "").substringBeforeLast("]}")
    val twice = registry.replace("\"tools\":[", "\"tools\":[$item, ")
    try { ToolRegistryParser.parse(twice); fail("duplicate id should fail") }
    catch (_: RegistryException) { }
  }

  @Test fun rejectsTraversalEntrypoint() {
    val unsafe = registry.replace("test/echo.sh", "../outside.sh")
    try { ToolRegistryParser.parse(unsafe); fail("traversal should fail") }
    catch (_: RegistryException) { }
  }

  @Test fun reportsMissingDependency() {
    val root = Files.createTempDirectory("sa4c-tool-test").toFile()
    File(root, "test").mkdirs()
    File(root, "test/echo.sh").writeText("echo ok")
    val result = manager(root, available = { false }).runTool("sa4c.test.echo")
    assertEquals(ToolErrorCode.DEPENDENCY_MISSING, result.errorCode)
  }

  @Test fun enforcesPermissionGate() {
    val root = Files.createTempDirectory("sa4c-tool-test").toFile()
    File(root, "test").mkdirs()
    File(root, "test/echo.sh").writeText("echo ok")
    val result = manager(root, allowed = false).runTool("sa4c.test.echo")
    assertEquals(ToolErrorCode.PERMISSION_DENIED, result.errorCode)
  }

  @Test fun rejectsMissingEntrypointAndUnknownTool() {
    val root = Files.createTempDirectory("sa4c-tool-test").toFile()
    assertEquals(ToolErrorCode.ENTRYPOINT_MISSING, manager(root).runTool("sa4c.test.echo").errorCode)
    assertEquals(ToolErrorCode.TOOL_NOT_FOUND, manager(root).runTool("missing").errorCode)
  }

  @Test fun runsThroughInjectedHostAndBoundsOutput() {
    val root = Files.createTempDirectory("sa4c-tool-test").toFile()
    File(root, "test").mkdirs()
    File(root, "test/echo.sh").writeText("echo ok")
    var seen = ""
    val m = ToolManager(registry, root, { true }, ToolPermissionGate { true },
      ToolCommandRunner { command, cwd ->
        seen = command
        assertEquals(root.canonicalFile, cwd.canonicalFile)
        ToolExecutionResult(true, 0, "0123456789")
      }, outputLimitChars = 5)
    val result = m.runTool("sa4c.test.echo")
    assertTrue(seen.startsWith("sh '"))
    assertEquals("01234", result.stdout)
    assertTrue(result.truncated)
  }
}
