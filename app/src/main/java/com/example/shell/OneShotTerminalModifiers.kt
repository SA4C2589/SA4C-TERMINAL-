package com.example.shell

/**
 * Holds Ctrl/Alt state for one virtual text-entry operation.
 * Modifier state is consumed by the first Unicode code point only.
 */
internal class OneShotTerminalModifiers(ctrl: Boolean, alt: Boolean) {
  private var ctrlPending = ctrl
  private var altPending = alt

  fun take(): Pair<Boolean, Boolean> {
    val result = ctrlPending to altPending
    ctrlPending = false
    altPending = false
    return result
  }
}
