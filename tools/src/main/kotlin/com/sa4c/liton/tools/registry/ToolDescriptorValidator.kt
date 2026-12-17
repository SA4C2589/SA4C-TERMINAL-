package com.sa4c.liton.tools.registry

/** Semantic rules that go beyond "is the JSON well-formed": formats, limits, cross-field consistency. */
object ToolDescriptorValidator {
    private val ID = Regex("^[a-z][a-z0-9]{0,15}(\\.[a-z][a-z0-9_-]{0,31}){1,3}$")
    private val SEMVER = Regex("^(0|[1-9]\\d*)\\.(0|[1-9]\\d*)\\.(0|[1-9]\\d*)(-[0-9A-Za-z.-]+)?$")
    private val PARAM_NAME = Regex("^[a-z][a-zA-Z0-9_]{0,31}$")
    private val KOTLIN_TARGET = Regex("^([a-z][a-z0-9_]*\\.)+[A-Z][A-Za-z0-9_]*$")
    private val CLI_TARGET = Regex("^[A-Za-z0-9._+-]+(/[A-Za-z0-9._+-]+)*$")
    private val PACKAGE_NAME = Regex("^[a-z0-9][a-z0-9+.-]*$")
    private val ERROR_CODE = Regex("^[A-Z][A-Z0-9_]{2,40}$")
    private val PLACEHOLDER = Regex("\\$\\{input\\.([a-z][a-zA-Z0-9_]*)}")

    fun validate(d: ToolDescriptor): List<ValidationError> {
        val e = ArrayList<ValidationError>()
        fun err(path: String, code: String, msg: String) { e.add(ValidationError(path, code, msg)) }
        fun hasControl(s: String) = s.any { it < ' ' || it == '\u007f' }

        if (d.schemaVersion != DESCRIPTOR_SCHEMA_VERSION)
            err("schemaVersion", "unsupported", "must be $DESCRIPTOR_SCHEMA_VERSION")

        // 1 id
        if (d.id.length > 64 || !ID.matches(d.id)) {
            err("id", "invalid_value", "must look like '<category>.<name>' (lowercase, dots, digits, '-' or '_'; max 64 chars)")
        } else if (!d.id.startsWith(d.category.id + ".")) {
            err("id", "constraint", "must start with its category prefix '${d.category.id}.'")
        }

        // 2 displayName, 3 description
        if (d.displayName.isBlank() || d.displayName.length > 64 || hasControl(d.displayName))
            err("displayName", "invalid_value", "must be 1-64 printable characters")
        if (d.description.isBlank() || d.description.length > 500 || d.description.any { it < ' ' && it != '\n' })
            err("description", "invalid_value", "must be 1-500 characters")

        // 4 version
        if (!SEMVER.matches(d.version)) err("version", "invalid_value", "must be semantic version MAJOR.MINOR.PATCH[-pre]")

        // 6 requiredEnvironment
        val env = d.requiredEnvironment
        if (env.runtime != RuntimeKind.PROOT_LINUX && env.distros.isNotEmpty())
            err("requiredEnvironment.distros", "constraint", "only allowed when runtime is 'proot-linux'")
        if (env.distros.toSet().size != env.distros.size) err("requiredEnvironment.distros", "duplicate", "duplicate distro")
        if (env.minSdk != null && env.minSdk !in 24..100) err("requiredEnvironment.minSdk", "invalid_value", "must be 24..100")

        // 7 permissions
        if (d.requiredPermissions.toSet().size != d.requiredPermissions.size)
            err("requiredPermissions", "duplicate", "duplicate permission")
        if (d.category == ToolCategory.NETWORK && ToolPermission.NETWORK_ACCESS !in d.requiredPermissions)
            err("requiredPermissions", "constraint", "network tools must declare 'network.access'")

        // 8 inputSchema
        val params = d.inputSchema.parameters
        if (params.size > 32) err("inputSchema.properties", "limit", "at most 32 parameters")
        if (params.map { it.name }.toSet().size != params.size) err("inputSchema.properties", "duplicate", "duplicate parameter name")
        params.forEachIndexed { _, p ->
            val base = "inputSchema.properties.${p.name}"
            if (!PARAM_NAME.matches(p.name)) err(base, "invalid_value", "parameter name must match ${PARAM_NAME.pattern}")
            if (p.description.isBlank() || p.description.length > 200) err("$base.description", "invalid_value", "must be 1-200 characters")
            if (p.enumValues.isNotEmpty() && p.type != ParamType.STRING) err("$base.enum", "constraint", "enum is only supported for string parameters")
            if (p.enumValues.size > 50 || p.enumValues.any { it.isBlank() || it.length > 100 }) err("$base.enum", "invalid_value", "up to 50 non-blank values (max 100 chars each)")
            if (p.enumValues.toSet().size != p.enumValues.size) err("$base.enum", "duplicate", "duplicate enum value")
            if (p.default != null) {
                val ok = when (p.type) {
                    ParamType.STRING -> p.default is String && (p.enumValues.isEmpty() || p.default in p.enumValues)
                    ParamType.INTEGER -> p.default is Long
                    ParamType.NUMBER -> p.default is Long || p.default is Double
                    ParamType.BOOLEAN -> p.default is Boolean
                }
                if (!ok) err("$base.default", "invalid_value", "does not match type '${p.type.id}'${if (p.enumValues.isNotEmpty()) " / enum" else ""}")
                if (p.required) err("$base.default", "constraint", "a required parameter must not have a default")
            }
        }
        val paramNames = params.map { it.name }.toSet()

        // 9 entryPoint
        val ep = d.entryPoint
        when (ep.type) {
            EntryType.KOTLIN -> {
                if (!KOTLIN_TARGET.matches(ep.target) || ep.target.length > 200)
                    err("entryPoint.target", "invalid_value", "must be a fully-qualified Kotlin/Java class name")
                if (ep.args.isNotEmpty()) err("entryPoint.args", "constraint", "args are only for 'cli' entry points")
                if (ep.packages.isNotEmpty()) err("entryPoint.packages", "constraint", "packages are only for 'cli' entry points")
            }
            EntryType.CLI -> {
                if (ep.target.length > 128 || !CLI_TARGET.matches(ep.target) || ep.target.split('/').any { it == ".." })
                    err("entryPoint.target", "invalid_value", "must be a bare command or path using only letters, digits and . _ + - / (no spaces, no '..', no shell characters)")
                if (ep.args.size > 32) err("entryPoint.args", "limit", "at most 32 args")
                ep.args.forEachIndexed { i, a ->
                    val path = "entryPoint.args[$i]"
                    if (a.length > 256 || a.any { it == '\u0000' || it == '\n' || it == '\r' || it == '`' })
                        err(path, "invalid_value", "arg too long or contains NUL, newline or backtick")
                    val stripped = PLACEHOLDER.replace(a, "")
                    if (stripped.contains('$')) err(path, "invalid_value", "'$' is only allowed as a \${input.<name>} placeholder")
                    PLACEHOLDER.findAll(a).forEach { m ->
                        if (m.groupValues[1] !in paramNames) err(path, "unknown_reference", "placeholder '${m.value}' refers to a parameter that is not in inputSchema")
                    }
                }
                if (ep.packages.size > 16 || ep.packages.any { !PACKAGE_NAME.matches(it) || it.length > 64 })
                    err("entryPoint.packages", "invalid_value", "up to 16 package names (lowercase letters, digits, + . -)")
                if (ep.packages.toSet().size != ep.packages.size) err("entryPoint.packages", "duplicate", "duplicate package")
            }
        }

        // 11 errorFormat
        val codes = d.errorFormat.codes
        if (codes.size > 50) err("errorFormat.codes", "limit", "at most 50 codes")
        if (codes.map { it.code }.toSet().size != codes.size) err("errorFormat.codes", "duplicate", "duplicate error code")
        codes.forEachIndexed { i, c ->
            if (!ERROR_CODE.matches(c.code)) err("errorFormat.codes[$i].code", "invalid_value", "must match ${ERROR_CODE.pattern}")
            if (c.description.isBlank() || c.description.length > 200) err("errorFormat.codes[$i].description", "invalid_value", "must be 1-200 characters")
        }

        // 12 cancellation
        val c = d.cancellation
        if (!c.supported && c.mode != CancelMode.NONE) err("cancellation.mode", "constraint", "must be 'none' when supported is false")
        if (c.supported && c.mode == CancelMode.NONE) err("cancellation.mode", "constraint", "must not be 'none' when supported is true")
        if (c.gracePeriodMs !in 0..60_000) err("cancellation.gracePeriodMs", "invalid_value", "must be 0..60000")
        if (c.mode == CancelMode.PROCESS_KILL && ep.type != EntryType.CLI) err("cancellation.mode", "constraint", "'process-kill' only applies to 'cli' entry points")

        // 13 testCoverage
        val t = d.testCoverage
        if (t.level == CoverageLevel.NONE && t.tests.isNotEmpty()) err("testCoverage.tests", "constraint", "must be empty when level is 'none'")
        if (t.level != CoverageLevel.NONE && t.tests.isEmpty()) err("testCoverage.tests", "constraint", "list at least one test when level is '${t.level.id}'")
        if (t.tests.size > 50 || t.tests.any { it.isBlank() || it.length > 200 }) err("testCoverage.tests", "invalid_value", "up to 50 non-blank entries (max 200 chars)")
        if (t.tests.toSet().size != t.tests.size) err("testCoverage.tests", "duplicate", "duplicate test reference")

        return e
    }
}
