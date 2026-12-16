package com.sa4c.liton.tools.registry

/** Contract version understood by this module. Bump only with a documented migration. */
const val DESCRIPTOR_SCHEMA_VERSION = 1

enum class ToolCategory(val id: String) {
    SYSTEM("system"), FILES("files"), NETWORK("network"), DEVELOPER("developer"),
    PACKAGES("packages"), ENVIRONMENT("environment"), UTILITIES("utilities");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

enum class RuntimeKind(val id: String) {
    ANY("any"), ANDROID_APP("android-app"), NATIVE_SHELL("native-shell"), PROOT_LINUX("proot-linux");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

enum class Distro(val id: String) {
    ALPINE("alpine"), DEBIAN("debian"), UBUNTU("ubuntu"), KALI("kali");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

/** Closed set: an unknown permission is rejected (fail closed). */
enum class ToolPermission(val id: String) {
    STORAGE_READ("storage.read"), STORAGE_WRITE("storage.write"), NETWORK_ACCESS("network.access"),
    PROCESS_READ("process.read"), ENVIRONMENT_READ("environment.read"), ENVIRONMENT_MODIFY("environment.modify"),
    USB("usb"), SENSORS("sensors"), ROOT("root");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

enum class EntryType(val id: String) {
    /** A Kotlin class (fully-qualified name) implementing the Tool interface (added in a later task). */
    KOTLIN("kotlin"),
    /** A command run WITHOUT a shell (argv list) inside the native shell or a PRoot environment. */
    CLI("cli");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

enum class OutputFormat(val id: String) {
    TEXT("text"), JSON("json"), LINES("lines"), FILE("file");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

enum class CancelMode(val id: String) {
    NONE("none"), COOPERATIVE("cooperative"), PROCESS_KILL("process-kill");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

enum class CoverageLevel(val id: String) {
    NONE("none"), UNIT("unit"), INTEGRATION("integration"), DEVICE("device");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

enum class ParamType(val id: String) {
    STRING("string"), INTEGER("integer"), NUMBER("number"), BOOLEAN("boolean");
    companion object { fun fromId(id: String) = values().firstOrNull { it.id == id } }
}

data class RequiredEnvironment(val runtime: RuntimeKind, val distros: List<Distro>, val minSdk: Int?)

/** [default] is a Long, Double, Boolean or String matching [type], or null. */
data class InputParam(
    val name: String, val type: ParamType, val description: String,
    val required: Boolean, val enumValues: List<String>, val default: Any?,
)

data class InputSchema(val parameters: List<InputParam>)

data class EntryPoint(val type: EntryType, val target: String, val args: List<String>, val packages: List<String>)

data class ErrorCode(val code: String, val description: String)

data class ErrorFormat(val codes: List<ErrorCode>)

data class Cancellation(val supported: Boolean, val mode: CancelMode, val gracePeriodMs: Int)

data class TestCoverage(val level: CoverageLevel, val tests: List<String>)

/**
 * The 13 fields required by the SA4C tools integration contract, plus [schemaVersion]:
 *  1 id, 2 displayName, 3 description, 4 version, 5 category, 6 requiredEnvironment,
 *  7 requiredPermissions, 8 inputSchema, 9 entryPoint, 10 outputFormat, 11 errorFormat,
 *  12 cancellation, 13 testCoverage.
 */
data class ToolDescriptor(
    val schemaVersion: Int,
    val id: String,
    val displayName: String,
    val description: String,
    val version: String,
    val category: ToolCategory,
    val requiredEnvironment: RequiredEnvironment,
    val requiredPermissions: List<ToolPermission>,
    val inputSchema: InputSchema,
    val entryPoint: EntryPoint,
    val outputFormat: OutputFormat,
    val errorFormat: ErrorFormat,
    val cancellation: Cancellation,
    val testCoverage: TestCoverage,
)

/** The 13 contract fields, in contract order (used by docs and by the schema consistency test). */
val CONTRACT_FIELDS: List<String> = listOf(
    "id", "displayName", "description", "version", "category", "requiredEnvironment",
    "requiredPermissions", "inputSchema", "entryPoint", "outputFormat", "errorFormat",
    "cancellation", "testCoverage",
)

/** [path] uses dotted/indexed notation, e.g. `entryPoint.args[1]`. */
data class ValidationError(val path: String, val code: String, val message: String) {
    override fun toString() = "$path: $message [$code]"
}

sealed class ParseResult {
    data class Success(val descriptor: ToolDescriptor) : ParseResult()
    data class Failure(val errors: List<ValidationError>) : ParseResult()
}
