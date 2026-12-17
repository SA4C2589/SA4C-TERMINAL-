package com.sa4c.liton.tools.registry

import kotlin.test.fail

internal object TestSupport {
    fun resourceText(path: String): String {
        val s = TestSupport::class.java.classLoader.getResourceAsStream(path) ?: fail("resource not found on classpath: $path")
        return s.use { String(it.readBytes(), Charsets.UTF_8) }
    }

    /** Minimal JSON writer so tests can mutate a parsed descriptor and serialize it again. */
    fun toJson(v: Any?): String = when (v) {
        null -> "null"
        is String -> "\"" + v.replace("\\", "\\\\").replace("\"", "\\\"").replace("\n", "\\n") + "\""
        is Boolean, is Long, is Int -> v.toString()
        is Double -> v.toString()
        is Map<*, *> -> v.entries.joinToString(",", "{", "}") { toJson(it.key as String) + ":" + toJson(it.value) }
        is List<*> -> v.joinToString(",", "[", "]") { toJson(it) }
        else -> fail("cannot serialize ${v::class}")
    }

    @Suppress("UNCHECKED_CAST")
    fun validMap(): MutableMap<String, Any?> = deepCopy(MiniJson.parse(resourceText("examples/network.ping.json"))) as MutableMap<String, Any?>

    @Suppress("UNCHECKED_CAST")
    fun deepCopy(v: Any?): Any? = when (v) {
        is Map<*, *> -> LinkedHashMap<String, Any?>().also { m -> v.forEach { (k, x) -> m[k as String] = deepCopy(x) } }
        is List<*> -> v.map { deepCopy(it) }.toMutableList()
        else -> v
    }

    @Suppress("UNCHECKED_CAST")
    fun at(map: Map<String, Any?>, vararg path: String): MutableMap<String, Any?> {
        var cur: Any? = map
        for (p in path) cur = (cur as Map<String, Any?>)[p]
        return cur as MutableMap<String, Any?>
    }

    fun parse(map: Map<String, Any?>): ParseResult = ToolDescriptorParser.parse(toJson(map))

    fun errorsOf(map: Map<String, Any?>): List<ValidationError> = (parse(map) as? ParseResult.Failure)?.errors ?: emptyList()

    fun assertError(errors: List<ValidationError>, path: String, code: String? = null) {
        if (errors.none { it.path == path && (code == null || it.code == code) })
            fail("expected an error at '$path'${code?.let { " [$it]" } ?: ""} but got: $errors")
    }
}
