package com.sa4c.liton.tools.registry

import kotlin.test.Test
import kotlin.test.assertEquals
import kotlin.test.assertFailsWith

class MiniJsonTest {
    @Test fun `parses scalars arrays and objects`() {
        val v = MiniJson.parse("""{"a":1,"b":[true,false,null,"x\n\u00e9"],"c":{"d":-2.5e2}}""") as Map<*, *>
        assertEquals(1L, v["a"])
        assertEquals(listOf(true, false, null, "x\né"), v["b"])
        assertEquals(-250.0, (v["c"] as Map<*, *>)["d"])
    }

    @Test fun `rejects what strict JSON rejects`() {
        for (bad in listOf("{\"a\":1,}", "[1,]", "{'a':1}", "[01]", "[1.]", "[.5]", "[+1]", "{\"a\" 1}", "[\"a\nb\"]", "/*c*/{}", "{\"a\":1,\"a\":2}", "[1] x", "nul", "[\"\\x\"]", "[\"\\u12\"]", "99999999999999999999"))
            assertFailsWith<JsonParseException>(bad) { MiniJson.parse(bad) }
    }

    @Test fun `limits nesting depth and size`() {
        assertFailsWith<JsonParseException> { MiniJson.parse("[".repeat(100) + "]".repeat(100)) }
        assertFailsWith<JsonParseException> { MiniJson.parse("\"" + "a".repeat(MiniJson.MAX_LENGTH) + "\"") }
        MiniJson.parse("[".repeat(MiniJson.MAX_DEPTH) + "]".repeat(MiniJson.MAX_DEPTH))
    }
}
