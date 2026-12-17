package com.example.data

import java.io.File
import java.io.IOException
import java.util.concurrent.atomic.AtomicBoolean
import java.util.concurrent.atomic.AtomicReference
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

class OneShotShellProcessRunnerTest {
  private val shell = if (File("/bin/sh").canExecute()) "/bin/sh" else "/system/bin/sh"

  @Test
  fun capturesOutputAndExitCode() {
    val result = OneShotShellProcessRunner.run(
      command = listOf(shell, "-c", "printf 'hello'; exit 7"),
      workDir = File("."),
      environment = emptyMap(),
      timeoutMillis = 2_000L,
    )

    assertEquals("hello", result.output)
    assertEquals(7, result.exitCode)
    assertFalse(result.timedOut)
    assertFalse(result.outputTruncated)
  }

  @Test
  fun timesOutAndTerminatesAStalledChild() {
    val result = OneShotShellProcessRunner.run(
      command = listOf(shell, "-c", "exec sleep 5"),
      workDir = File("."),
      environment = emptyMap(),
      timeoutMillis = 100L,
    )

    assertTrue(result.timedOut)
    assertNotNull(result.exitCode)
  }

  @Test
  fun writesAndClosesChildStandardInput() {
    val result = OneShotShellProcessRunner.run(
      command = listOf(shell, "-c", "cat"),
      workDir = File("."),
      environment = emptyMap(),
      stdin = "input-data".toByteArray(),
      timeoutMillis = 2_000L,
    )

    assertEquals("input-data", result.output)
    assertEquals(0, result.exitCode)
    assertFalse(result.timedOut)
  }

  @Test
  fun drainsLargeOutputAndCapsCapturedBytes() {
    val result = OneShotShellProcessRunner.run(
      command = listOf(shell, "-c", "i=0; while [ \"\$i\" -lt 20000 ]; do printf '0123456789'; i=$((i+1)); done"),
      workDir = File("."),
      environment = emptyMap(),
      timeoutMillis = 5_000L,
      maxOutputBytes = 1024,
    )

    assertEquals(1024, result.output.toByteArray(Charsets.UTF_8).size)
    assertTrue(result.outputTruncated)
    assertFalse(result.timedOut)
  }

  @Test
  fun interruptionForceStopsChildAndPreservesInterruptStatus() {
    val failure = AtomicReference<Throwable?>()
    val interruptPreserved = AtomicBoolean(false)
    val worker = Thread {
      try {
        OneShotShellProcessRunner.run(
          command = listOf(shell, "-c", "exec sleep 5"),
          workDir = File("."),
          environment = emptyMap(),
          timeoutMillis = 10_000L,
        )
      } catch (error: Throwable) {
        failure.set(error)
      } finally {
        interruptPreserved.set(Thread.currentThread().isInterrupted)
      }
    }

    worker.start()
    Thread.sleep(200L)
    worker.interrupt()
    worker.join(3_000L)

    assertFalse("Interrupted runner must finish after stopping its child.", worker.isAlive)
    assertTrue(failure.get() is IOException)
    assertTrue("Caller interrupt status must be restored.", interruptPreserved.get())
  }

  @Test
  fun rejectsInvalidExecutionLimits() {
    val command = listOf(shell, "-c", "true")
    assertTrue(runCatching {
      OneShotShellProcessRunner.run(command, File("."), emptyMap(), timeoutMillis = 0L)
    }.isFailure)
    assertTrue(runCatching {
      OneShotShellProcessRunner.run(command, File("."), emptyMap(), maxOutputBytes = -1)
    }.isFailure)
  }
}
