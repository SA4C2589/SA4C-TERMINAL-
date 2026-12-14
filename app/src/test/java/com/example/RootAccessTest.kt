package com.example

import com.example.terminal.RootAccessEvaluator
import com.example.terminal.RootAccessStatus
import org.junit.Assert.assertEquals
import org.junit.Test

class RootAccessTest {
  @Test
  fun `missing su is not considered rooted`() {
    assertEquals(
      RootAccessStatus.SU_NOT_FOUND,
      RootAccessEvaluator.evaluate(false, false, null, "").status,
    )
  }

  @Test
  fun `effective uid zero confirms root`() {
    assertEquals(
      RootAccessStatus.ROOT_CONFIRMED,
      RootAccessEvaluator.evaluate(true, false, 0, "0\n").status,
    )
  }

  @Test
  fun `nonzero effective uid does not confirm root`() {
    assertEquals(
      RootAccessStatus.NOT_ROOT,
      RootAccessEvaluator.evaluate(true, false, 0, "2000\n").status,
    )
  }

  @Test
  fun `manager denial is reported separately`() {
    assertEquals(
      RootAccessStatus.AUTHORIZATION_DENIED,
      RootAccessEvaluator.evaluate(true, false, 1, "su: permission denied").status,
    )
  }

  @Test
  fun `timeout is reported separately`() {
    assertEquals(
      RootAccessStatus.TIMED_OUT,
      RootAccessEvaluator.evaluate(true, true, null, "").status,
    )
  }

  @Test
  fun `unexpected successful output is not treated as root`() {
    assertEquals(
      RootAccessStatus.ERROR,
      RootAccessEvaluator.evaluate(true, false, 0, "granted").status,
    )
  }
}
