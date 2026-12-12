package com.example.terminal

import android.os.Build
import com.example.model.TerminalLineKind
import java.io.File
import java.util.concurrent.TimeUnit

object RootBridge {

  private val suPaths =
    listOf(
      "/system/bin/su",
      "/system/xbin/su",
      "/sbin/su",
      "/su/bin/su",
      "/vendor/bin/su",
      "/debug_ramdisk/su",
      "/data/local/su",
      "/data/local/bin/su",
    )

  private fun waitForProcess(proc: Process, timeout: Long, unit: TimeUnit): Boolean {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      return proc.waitFor(timeout, unit)
    }
    val deadline = System.currentTimeMillis() + unit.toMillis(timeout)
    while (System.currentTimeMillis() < deadline) {
      val exited =
        try {
          proc.exitValue()
          true
        } catch (_: IllegalThreadStateException) {
          false
        }
      if (exited) return true
      Thread.sleep(25L)
    }
    return false
  }

  private fun forceStopProcess(proc: Process) {
    if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.O) {
      proc.destroyForcibly()
    } else {
      proc.destroy()
    }
  }

  fun findSuBinary(): String? {
    val direct = suPaths.firstOrNull { path ->
      try {
        val f = File(path)
        f.exists() && f.canExecute()
      } catch (_: Exception) {
        false
      }
    }
    if (direct != null) return direct
    return try {
      val proc = ProcessBuilder("/system/bin/sh", "-c", "command -v su").start()
      waitForProcess(proc, 1500, TimeUnit.MILLISECONDS)
      val out = proc.inputStream.bufferedReader().readText().trim()
      if (proc.exitValue() == 0 && out.isNotBlank()) out else null
    } catch (_: Exception) {
      null
    }
  }

  fun isDeviceRooted(): Boolean = findSuBinary() != null

  fun runRootCommand(command: String, workDir: File): Pair<Boolean, List<Pair<String, TerminalLineKind>>> {
    val suBin = findSuBinary()
      ?: return false to listOf(
        "Root binary (su) not detected — running in Standard Unrooted Mode." to TerminalLineKind.WARNING
      )
    return try {
      val pb = ProcessBuilder(suBin, "-c", command)
      pb.directory(workDir)
      pb.redirectErrorStream(true)
      val proc = pb.start()
      val finished = waitForProcess(proc, 12, TimeUnit.SECONDS)
      val out = proc.inputStream.bufferedReader().readLines()
      if (!finished) {
        forceStopProcess(proc)
        false to (out.map { it to TerminalLineKind.OUTPUT } + ("su command timed out after 12s" to TerminalLineKind.WARNING))
      } else {
        val ok = proc.exitValue() == 0
        val lines =
          if (out.isEmpty()) listOf("[root exit=${proc.exitValue()}]" to if (ok) TerminalLineKind.SUCCESS else TerminalLineKind.ERROR)
          else out.map { it to if (ok) TerminalLineKind.OUTPUT else TerminalLineKind.WARNING }
        ok to lines
      }
    } catch (e: Exception) {
      false to listOf("Root execution failed (${e.message}) — falling back to Standard Mode." to TerminalLineKind.WARNING)
    }
  }
}
