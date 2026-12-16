package com.sa4c.liton.tools.registry

/** Parses a descriptor JSON document into a [ToolDescriptor], reporting every problem with a field path. */
object ToolDescriptorParser {

    fun parse(json: String): ParseResult {
        val root = try {
            MiniJson.parse(json)
        } catch (ex: JsonParseException) {
            return ParseResult.Failure(listOf(ValidationError("$", "malformed_json", ex.message ?: "malformed JSON")))
        }
        val errors = ArrayList<ValidationError>()
        @Suppress("UNCHECKED_CAST")
        val map = root as? Map<String, Any?>
        if (map == null) {
            return ParseResult.Failure(listOf(ValidationError("$", "type", "top-level value must be an object")))
        }
        val d = build(Node("", map, errors))
        if (errors.isNotEmpty() || d == null) return ParseResult.Failure(errors)
        val semantic = ToolDescriptorValidator.validate(d)
        return if (semantic.isEmpty()) ParseResult.Success(d) else ParseResult.Failure(semantic)
    }

    /** Wraps one JSON object plus its path and collects errors. */
    private class Node(val path: String, val map: Map<String, Any?>, val errors: MutableList<ValidationError>) {
        fun p(key: String) = if (path.isEmpty()) key else "$path.$key"
        fun err(path: String, code: String, msg: String) { errors.add(ValidationError(path, code, msg)) }

        fun unknownKeys(allowed: Set<String>) {
            map.keys.filter { it !in allowed }.forEach { err(p(it), "unknown_field", "unknown field") }
        }
        fun has(key: String) = map.containsKey(key)

        fun str(key: String, required: Boolean = true): String? {
            if (!has(key)) { if (required) err(p(key), "required", "missing required field"); return null }
            return (map[key] as? String) ?: run { err(p(key), "type", "must be a string"); null }
        }
        fun bool(key: String): Boolean? {
            if (!has(key)) { err(p(key), "required", "missing required field"); return null }
            return (map[key] as? Boolean) ?: run { err(p(key), "type", "must be a boolean"); null }
        }
        fun int(key: String, required: Boolean = true): Int? {
            if (!has(key)) { if (required) err(p(key), "required", "missing required field"); return null }
            val v = map[key]
            if (v is Long && v in Int.MIN_VALUE..Int.MAX_VALUE) return v.toInt()
            err(p(key), "type", "must be an integer"); return null
        }
        fun obj(key: String, required: Boolean = true): Node? {
            if (!has(key)) { if (required) err(p(key), "required", "missing required field"); return null }
            @Suppress("UNCHECKED_CAST")
            val m = map[key] as? Map<String, Any?>
            if (m == null) { err(p(key), "type", "must be an object"); return null }
            return Node(p(key), m, errors)
        }
        fun strList(key: String, required: Boolean = true): List<String>? {
            if (!has(key)) { if (required) err(p(key), "required", "missing required field"); return null }
            val l = map[key] as? List<*>
            if (l == null) { err(p(key), "type", "must be an array of strings"); return null }
            val out = ArrayList<String>()
            l.forEachIndexed { i, v -> if (v is String) out.add(v) else err("${p(key)}[$i]", "type", "must be a string") }
            return out
        }
        fun <E> enumOf(key: String, lookup: (String) -> E?, values: String): E? {
            val s = str(key) ?: return null
            return lookup(s) ?: run { err(p(key), "invalid_value", "'$s' is not one of: $values"); null }
        }
    }

    private fun build(n: Node): ToolDescriptor? {
        n.unknownKeys(setOf("schemaVersion") + CONTRACT_FIELDS)
        val schemaVersion = n.int("schemaVersion")
        val id = n.str("id")
        val displayName = n.str("displayName")
        val description = n.str("description")
        val version = n.str("version")
        val category = n.enumOf("category", ToolCategory::fromId, ToolCategory.values().joinToString { it.id })
        val env = n.obj("requiredEnvironment")?.let(::buildEnv)
        val perms = buildPermissions(n)
        val input = n.obj("inputSchema")?.let(::buildInput)
        val entry = n.obj("entryPoint")?.let(::buildEntry)
        val output = n.enumOf("outputFormat", OutputFormat::fromId, OutputFormat.values().joinToString { it.id })
        val errFmt = n.obj("errorFormat")?.let(::buildErrorFormat)
        val cancel = n.obj("cancellation")?.let(::buildCancellation)
        val cov = n.obj("testCoverage")?.let(::buildCoverage)
        if (n.errors.isNotEmpty()) return null
        return ToolDescriptor(
            schemaVersion!!, id!!, displayName!!, description!!, version!!, category!!, env!!, perms!!,
            input!!, entry!!, output!!, errFmt!!, cancel!!, cov!!,
        )
    }

    private fun buildEnv(n: Node): RequiredEnvironment? {
        n.unknownKeys(setOf("runtime", "distros", "minSdk"))
        val runtime = n.enumOf("runtime", RuntimeKind::fromId, RuntimeKind.values().joinToString { it.id })
        val distros = ArrayList<Distro>()
        n.strList("distros", required = false)?.forEachIndexed { i, s ->
            val d = Distro.fromId(s)
            if (d == null) n.err("${n.p("distros")}[$i]", "invalid_value", "'$s' is not one of: ${Distro.values().joinToString { it.id }}") else distros.add(d)
        }
        val minSdk = n.int("minSdk", required = false)
        return if (runtime == null) null else RequiredEnvironment(runtime, distros, minSdk)
    }

    private fun buildPermissions(n: Node): List<ToolPermission>? {
        val raw = n.strList("requiredPermissions") ?: return null
        val out = ArrayList<ToolPermission>()
        raw.forEachIndexed { i, s ->
            val p = ToolPermission.fromId(s)
            if (p == null) n.err("requiredPermissions[$i]", "invalid_value", "unknown permission '$s' (allowed: ${ToolPermission.values().joinToString { it.id }})") else out.add(p)
        }
        return out
    }

    private fun buildInput(n: Node): InputSchema? {
        n.unknownKeys(setOf("type", "properties", "required"))
        val type = n.str("type")
        if (type != null && type != "object") n.err(n.p("type"), "invalid_value", "must be 'object'")
        val props = n.obj("properties")
        val required = n.strList("required", required = false) ?: emptyList()
        val params = ArrayList<InputParam>()
        props?.map?.keys?.forEach { name ->
            val pn = props.obj(name) ?: return@forEach
            pn.unknownKeys(setOf("type", "description", "enum", "default"))
            val t = pn.enumOf("type", ParamType::fromId, ParamType.values().joinToString { it.id })
            val desc = pn.str("description")
            val enumVals = pn.strList("enum", required = false) ?: emptyList()
            val def = if (pn.has("default")) pn.map["default"] else null
            if (pn.has("default") && def != null && def !is String && def !is Long && def !is Double && def !is Boolean)
                pn.err(pn.p("default"), "type", "must be a string, number or boolean")
            if (t != null && desc != null) params.add(InputParam(name, t, desc, name in required, enumVals, def))
        }
        required.forEach { r ->
            if (props == null || !props.map.containsKey(r)) n.err(n.p("required"), "unknown_reference", "'$r' is not in properties")
        }
        return if (props == null) null else InputSchema(params)
    }

    private fun buildEntry(n: Node): EntryPoint? {
        n.unknownKeys(setOf("type", "target", "args", "packages"))
        val type = n.enumOf("type", EntryType::fromId, EntryType.values().joinToString { it.id })
        val target = n.str("target")
        val args = n.strList("args", required = false) ?: emptyList()
        val pkgs = n.strList("packages", required = false) ?: emptyList()
        return if (type == null || target == null) null else EntryPoint(type, target, args, pkgs)
    }

    private fun buildErrorFormat(n: Node): ErrorFormat? {
        n.unknownKeys(setOf("codes"))
        if (!n.has("codes")) { n.err(n.p("codes"), "required", "missing required field"); return null }
        val l = n.map["codes"] as? List<*>
        if (l == null) { n.err(n.p("codes"), "type", "must be an array"); return null }
        val out = ArrayList<ErrorCode>()
        l.forEachIndexed { i, v ->
            @Suppress("UNCHECKED_CAST")
            val m = v as? Map<String, Any?>
            if (m == null) { n.err("${n.p("codes")}[$i]", "type", "must be an object"); return@forEachIndexed }
            val cn = Node("${n.p("codes")}[$i]", m, n.errors)
            cn.unknownKeys(setOf("code", "description"))
            val code = cn.str("code"); val desc = cn.str("description")
            if (code != null && desc != null) out.add(ErrorCode(code, desc))
        }
        return ErrorFormat(out)
    }

    private fun buildCancellation(n: Node): Cancellation? {
        n.unknownKeys(setOf("supported", "mode", "gracePeriodMs"))
        val supported = n.bool("supported")
        val mode = n.enumOf("mode", CancelMode::fromId, CancelMode.values().joinToString { it.id })
        val grace = n.int("gracePeriodMs")
        return if (supported == null || mode == null || grace == null) null else Cancellation(supported, mode, grace)
    }

    private fun buildCoverage(n: Node): TestCoverage? {
        n.unknownKeys(setOf("level", "tests"))
        val level = n.enumOf("level", CoverageLevel::fromId, CoverageLevel.values().joinToString { it.id })
        val tests = n.strList("tests")
        return if (level == null || tests == null) null else TestCoverage(level, tests)
    }
}
