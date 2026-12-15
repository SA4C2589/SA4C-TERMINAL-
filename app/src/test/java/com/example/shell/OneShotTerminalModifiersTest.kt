package com.example.shell

import org.junit.Assert.assertEquals
import org.junit.Test

class OneShotTerminalModifiersTest {
  @Test
  fun `modifiers apply to first character only`() {
    val modifiers = OneShotTerminalModifiers(ctrl = true, alt = true)

    assertEquals(true to true, modifiers.take())
    assertEquals(false to false, modifiers.take())
    assertEquals(false to false, modifiers.take())
  }

  @Test
  fun `disabled modifiers remain disabled`() {
    val modifiers = OneShotTerminalModifiers(ctrl = false, alt = true)

    assertEquals(false to true, modifiers.take())
    assertEquals(false to false, modifiers.take())
  }
}
