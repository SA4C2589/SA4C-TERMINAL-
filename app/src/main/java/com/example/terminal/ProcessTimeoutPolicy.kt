package com.example.terminal

/** Monotonic timeout arithmetic shared by legacy process-wait fallbacks. */
internal object ProcessTimeoutPolicy {
  fun hasTimedOut(
    startElapsedRealtimeMs: Long,
    nowElapsedRealtimeMs: Long,
    timeoutMillis: Long,
  ): Boolean {
    if (timeoutMillis <= 0L) return true
    val elapsedMillis = (nowElapsedRealtimeMs - startElapsedRealtimeMs).coerceAtLeast(0L)
    return elapsedMillis >= timeoutMillis
  }
}
