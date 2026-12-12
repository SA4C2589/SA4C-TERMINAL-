package com.example.terminal

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.AnnotatedString
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.buildAnnotatedString
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import com.example.ui.theme.AmberRoot
import com.example.ui.theme.CyberCyan
import com.example.ui.theme.KaliCrimson
import com.example.ui.theme.PhosphorEmerald
import com.example.ui.theme.VioletCrate
import com.example.ui.theme.WindowsAzure

object AnsiTextParser {

  private val ansiSgrRegex = Regex("\u001B\\[([0-9;]*)m")
  private val nonSgrControlRegex = Regex("\u001B\\[[0-9;?]*[A-Za-ln-z]|\\u001B\\][^\u0007\u001B]*(?:\u0007|\u001B\\\\)")

  fun normalizeVt100(raw: String): String {
    val cleaned = nonSgrControlRegex.replace(raw, "")
    return if (cleaned.contains('\r')) {
      val segments = cleaned.split('\r').filter { it.isNotEmpty() }
      segments.lastOrNull() ?: ""
    } else {
      cleaned
    }
  }

  fun parse(rawInput: String, defaultColor: Color): AnnotatedString {
    val raw = normalizeVt100(rawInput)
    if (!raw.contains('\u001B')) {
      return AnnotatedString(raw)
    }
    return buildAnnotatedString {
      var cursor = 0
      var currentStyle = SpanStyle(color = defaultColor)
      for (match in ansiSgrRegex.findAll(raw)) {
        if (match.range.first > cursor) {
          pushStyle(currentStyle)
          append(raw.substring(cursor, match.range.first))
          pop()
        }
        val codes =
          match.groupValues[1]
            .split(';')
            .mapNotNull { it.toIntOrNull() }
            .ifEmpty { listOf(0) }
        currentStyle = applyCodes(currentStyle, codes, defaultColor)
        cursor = match.range.last + 1
      }
      if (cursor < raw.length) {
        pushStyle(currentStyle)
        append(raw.substring(cursor))
        pop()
      }
    }
  }

  private fun applyCodes(base: SpanStyle, codes: List<Int>, defaultColor: Color): SpanStyle {
    var style = base
    for (code in codes) {
      style =
        when (code) {
          0 -> SpanStyle(color = defaultColor)
          1 -> style.copy(fontWeight = FontWeight.Bold)
          3 -> style.copy(fontStyle = FontStyle.Italic)
          4 -> style.copy(textDecoration = TextDecoration.Underline)
          30 -> style.copy(color = Color(0xFF475569))
          31, 91 -> style.copy(color = KaliCrimson)
          32, 92 -> style.copy(color = PhosphorEmerald)
          33, 93 -> style.copy(color = AmberRoot)
          34, 94 -> style.copy(color = WindowsAzure)
          35, 95 -> style.copy(color = VioletCrate)
          36, 96 -> style.copy(color = CyberCyan)
          37, 97 -> style.copy(color = Color(0xFFF8FAFC))
          39 -> style.copy(color = defaultColor)
          else -> style
        }
    }
    return style
  }
}
