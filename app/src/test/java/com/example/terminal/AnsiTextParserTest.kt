package com.example.terminal

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import com.example.ui.theme.KaliCrimson
import com.example.ui.theme.WindowsAzure
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AnsiTextParserTest {
  @Test
  fun `parses standard foreground background and text attributes`() {
    val parsed = AnsiTextParser.parse("\u001B[31;44;1;3;4mA", Color.White)
    val span = parsed.spanStyles.single()

    assertEquals(0, span.start)
    assertEquals(1, span.end)
    assertEquals(KaliCrimson, span.item.color)
    assertEquals(WindowsAzure, span.item.background)
    assertEquals(FontWeight.Bold, span.item.fontWeight)
    assertEquals(FontStyle.Italic, span.item.fontStyle)
    assertEquals(TextDecoration.Underline, span.item.textDecoration)
  }

  @Test
  fun `supports individual SGR attribute resets and background reset`() {
    val parsed = AnsiTextParser.parse(
      "\u001B[31;44;1;3;4mA\u001B[22;23;24;49mB",
      Color.White,
    )
    val resetSpan = parsed.spanStyles.last()

    assertEquals(1, resetSpan.start)
    assertEquals(2, resetSpan.end)
    assertEquals(FontWeight.Normal, resetSpan.item.fontWeight)
    assertEquals(FontStyle.Normal, resetSpan.item.fontStyle)
    assertEquals(TextDecoration.None, resetSpan.item.textDecoration)
    assertEquals(Color.Unspecified, resetSpan.item.background)
    assertEquals(KaliCrimson, resetSpan.item.color)
  }

  @Test
  fun `full SGR reset restores the default foreground and clears other styling`() {
    val parsed = AnsiTextParser.parse(
      "\u001B[31;44;1mA\u001B[0mB",
      Color.White,
    )
    val resetSpan = parsed.spanStyles.last()

    assertEquals(Color.White, resetSpan.item.color)
    assertEquals(Color.Unspecified, resetSpan.item.background)
    assertTrue(resetSpan.item.fontWeight == null || resetSpan.item.fontWeight == FontWeight.Normal)
  }
}
