package com.sa4c.liton.tools.registry

/** Thrown for malformed JSON. [position] is the character offset of the problem. */
class JsonParseException(message: String, val position: Int) : Exception("$message (at offset $position)")

/**
 * Small, dependency-free, strict JSON parser used by the tools registry so the `:tools` module
 * stays a pure JVM module with no third-party runtime dependency.
 *
 * Strictness: no comments, no trailing commas, duplicate object keys are rejected, nesting depth
 * and document size are limited. Values map to: Map<String, Any?> (insertion ordered), List<Any?>,
 * String, Long, Double, Boolean, null.
 */
object MiniJson {
    const val MAX_DEPTH = 32
    const val MAX_LENGTH = 1_000_000

    fun parse(text: String): Any? {
        if (text.length > MAX_LENGTH) throw JsonParseException("document too large", 0)
        val p = Parser(text)
        p.skipWs()
        val v = p.value(0)
        p.skipWs()
        if (!p.atEnd()) throw JsonParseException("unexpected trailing content", p.pos)
        return v
    }

    private class Parser(val s: String) {
        var pos = 0

        fun atEnd() = pos >= s.length
        fun fail(msg: String): Nothing = throw JsonParseException(msg, pos)

        fun skipWs() {
            while (pos < s.length && (s[pos] == ' ' || s[pos] == '\n' || s[pos] == '\r' || s[pos] == '\t')) pos++
        }

        fun value(depth: Int): Any? {
            if (depth > MAX_DEPTH) fail("nesting too deep")
            if (atEnd()) fail("unexpected end of input")
            val c = s[pos]
            return when {
                c == '{' -> obj(depth)
                c == '[' -> arr(depth)
                c == '"' -> str()
                c == 't' -> literal("true", true)
                c == 'f' -> literal("false", false)
                c == 'n' -> literal("null", null)
                c == '-' || c in '0'..'9' -> num()
                else -> fail("unexpected character '$c'")
            }
        }

        fun literal(word: String, v: Any?): Any? {
            if (!s.startsWith(word, pos)) fail("invalid literal")
            pos += word.length
            return v
        }

        fun obj(depth: Int): Map<String, Any?> {
            pos++ // {
            val m = LinkedHashMap<String, Any?>()
            skipWs()
            if (!atEnd() && s[pos] == '}') { pos++; return m }
            while (true) {
                skipWs()
                if (atEnd() || s[pos] != '"') fail("expected string key")
                val key = str()
                if (m.containsKey(key)) fail("duplicate key '$key'")
                skipWs()
                if (atEnd() || s[pos] != ':') fail("expected ':'")
                pos++
                skipWs()
                m[key] = value(depth + 1)
                skipWs()
                if (atEnd()) fail("unterminated object")
                when (s[pos]) {
                    ',' -> pos++
                    '}' -> { pos++; return m }
                    else -> fail("expected ',' or '}'")
                }
            }
        }

        fun arr(depth: Int): List<Any?> {
            pos++ // [
            val l = ArrayList<Any?>()
            skipWs()
            if (!atEnd() && s[pos] == ']') { pos++; return l }
            while (true) {
                skipWs()
                l.add(value(depth + 1))
                skipWs()
                if (atEnd()) fail("unterminated array")
                when (s[pos]) {
                    ',' -> pos++
                    ']' -> { pos++; return l }
                    else -> fail("expected ',' or ']'")
                }
            }
        }

        fun str(): String {
            pos++ // opening quote
            val sb = StringBuilder()
            while (true) {
                if (atEnd()) fail("unterminated string")
                val c = s[pos++]
                when {
                    c == '"' -> return sb.toString()
                    c == '\\' -> {
                        if (atEnd()) fail("unterminated escape")
                        when (val e = s[pos++]) {
                            '"' -> sb.append('"'); '\\' -> sb.append('\\'); '/' -> sb.append('/')
                            'b' -> sb.append('\b'); 'f' -> sb.append('\u000C'); 'n' -> sb.append('\n')
                            'r' -> sb.append('\r'); 't' -> sb.append('\t')
                            'u' -> {
                                if (pos + 4 > s.length) fail("bad unicode escape")
                                val hex = s.substring(pos, pos + 4)
                                val code = hex.toIntOrNull(16) ?: fail("bad unicode escape")
                                sb.append(code.toChar()); pos += 4
                            }
                            else -> fail("invalid escape '\\$e'")
                        }
                    }
                    c < ' ' -> fail("control character in string")
                    else -> sb.append(c)
                }
            }
        }

        fun num(): Any {
            val start = pos
            if (s[pos] == '-') pos++
            if (atEnd()) fail("bad number")
            if (s[pos] == '0') pos++
            else if (s[pos] in '1'..'9') { while (!atEnd() && s[pos] in '0'..'9') pos++ }
            else fail("bad number")
            var isInt = true
            if (!atEnd() && s[pos] == '.') {
                isInt = false; pos++
                val d = pos
                while (!atEnd() && s[pos] in '0'..'9') pos++
                if (pos == d) fail("bad number")
            }
            if (!atEnd() && (s[pos] == 'e' || s[pos] == 'E')) {
                isInt = false; pos++
                if (!atEnd() && (s[pos] == '+' || s[pos] == '-')) pos++
                val d = pos
                while (!atEnd() && s[pos] in '0'..'9') pos++
                if (pos == d) fail("bad number")
            }
            val text = s.substring(start, pos)
            if (isInt) return text.toLongOrNull() ?: fail("integer out of range")
            val d = text.toDouble()
            if (d.isNaN() || d.isInfinite()) fail("number out of range")
            return d
        }
    }
}
