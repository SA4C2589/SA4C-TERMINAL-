package com.example.terminal

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ProcessTimeoutPolicyTest {
  @Test
  fun timeoutIsNotReachedBeforeDeadline() {
    assertFalse(ProcessTimeoutPolicy.hasTimedOut(1_000L, 1_999L, 1_000L))
  }

  @Test
  fun timeoutIsReachedAtDeadline() {
    assertTrue(ProcessTimeoutPolicy.hasTimedOut(1_000L, 2_000L, 1_000L))
  }

  @Test
  fun timeoutIsReachedAfterDeadline() {
    assertTrue(ProcessTimeoutPolicy.hasTimedOut(1_000L, 2_500L, 1_000L))
  }

  @Test
  fun backwardsClockSampleDoesNotCreateNegativeElapsedDuration() {
    assertFalse(ProcessTimeoutPolicy.hasTimedOut(2_000L, 1_000L, 1_000L))
  }

  @Test
  fun nonPositiveTimeoutIsImmediatelyExpired() {
    assertTrue(ProcessTimeoutPolicy.hasTimedOut(1_000L, 1_000L, 0L))
    assertTrue(ProcessTimeoutPolicy.hasTimedOut(1_000L, 1_000L, -1L))
  }
}
