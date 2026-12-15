package com.example.tools

import org.json.JSONArray
import org.json.JSONObject

data class ToolRequirement(val type: String, val name: String, val minimumVersion: String? = null)

data class ToolPermissions(
  val network: String,
  val filesystem: String,
  val elevation: String,
)

data class ToolStatus(
  val distribution: String,
  val integration: String,
  val testStatus: String,
)

data class ToolDefinition(
  val id: String,
  val name: String,
  val description: String,
  val version: String,
  val category: String,
  val entrypoint: String,
  val executionInterface: String,
  val command: String,
  val requirements: List<ToolRequirement>,
  val permissions: ToolPermissions,
  val status: ToolStatus,
)

data class ToolRegistry(val schemaVersion: Int, val registryVersion: String, val tools: List<ToolDefinition>)

class RegistryException(message: String) : IllegalArgumentException(message)

object ToolRegistryParser {
  private val idPattern = Regex("^[a-z0-9]+(?:[.-][a-z0-9]+)*$")
  private val safePathPattern = Regex("^[A-Za-z0-9._/-]+$")

  fun parse(json: String): ToolRegistry {
    val root = try { JSONObject(json) } catch (e: Exception) {
      throw RegistryException("Registry JSON is invalid: ${e.message ?: "parse error"}")
    }
    val schema = root.optInt("schema_version", -1)
    if (schema != 1) throw RegistryException("Unsupported registry schema_version: $schema")
    val version = root.optString("registry_version").takeIf { it.isNotBlank() }
      ?: throw RegistryException("registry_version is required")
    val array = root.optJSONArray("tools") ?: throw RegistryException("tools array is required")
    val ids = HashSet<String>()
    val tools = (0 until array.length()).map { index ->
      val item = array.optJSONObject(index) ?: throw RegistryException("tools[$index] must be an object")
      val id = required(item, "id")
      if (!idPattern.matches(id) || !ids.add(id)) throw RegistryException("Invalid or duplicate tool id: $id")
      val name = required(item, "name")
      val description = required(item, "description")
      val toolVersion = required(item, "version")
      val category = required(item, "category")
      val entrypoint = required(item, "entrypoint")
      if (!safePathPattern.matches(entrypoint) || entrypoint.startsWith("/") ||
        entrypoint.split('/').any { it == ".." || it.isBlank() }) {
        throw RegistryException("Unsafe entrypoint for $id")
      }
      val execution = item.optJSONObject("execution") ?: throw RegistryException("execution is required for $id")
      val executionInterface = required(execution, "interface")
      val command = required(execution, "command")
      val reqArray = item.optJSONArray("requirements") ?: JSONArray()
      val requirements = (0 until reqArray.length()).map { reqIndex ->
        val req = reqArray.optJSONObject(reqIndex) ?: throw RegistryException("Invalid requirement in $id")
        ToolRequirement(required(req, "type"), required(req, "name"),
          req.optString("minimum_version").takeIf { it.isNotBlank() && it != "null" })
      }
      val p = item.optJSONObject("permissions") ?: throw RegistryException("permissions are required for $id")
      val permissions = ToolPermissions(required(p, "network"), required(p, "filesystem"), required(p, "elevation"))
      if (permissions.elevation != "never") throw RegistryException("Elevated tools are not supported: $id")
      val s = item.optJSONObject("status") ?: throw RegistryException("status is required for $id")
      val status = ToolStatus(required(s, "distribution"), required(s, "integration"), required(s, "test_status"))
      ToolDefinition(id, name, description, toolVersion, category, entrypoint,
        executionInterface, command, requirements, permissions, status)
    }
    return ToolRegistry(schema, version, tools)
  }

  private fun required(obj: JSONObject, key: String): String =
    obj.optString(key).takeIf { it.isNotBlank() && it != "null" }
      ?: throw RegistryException("Required field '$key' is missing")
}
