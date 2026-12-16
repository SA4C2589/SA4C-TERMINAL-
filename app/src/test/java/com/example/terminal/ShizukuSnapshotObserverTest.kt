package com.example.terminal

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class ShizukuSnapshotObserverTest {
  @Test
  fun observerReceivesSnapshot() {
    val snapshot = ShizukuRuntimeSnapshot(state = ShizukuConnectionState.CONNECTED)
    var received: ShizukuRuntimeSnapshot? = null

    val delivered = notifyShizukuSnapshotObserver(snapshot) { received = it }

    assertTrue(delivered)
    assertTrue(received === snapshot)
  }

  @Test
  fun observerRuntimeFailureIsContained() {
    val snapshot = ShizukuRuntimeSnapshot(state = ShizukuConnectionState.AUTHORIZED)

    val delivered = notifyShizukuSnapshotObserver(snapshot) {
      throw IllegalStateException("observer failure")
    }

    assertFalse(delivered)
  }
}
