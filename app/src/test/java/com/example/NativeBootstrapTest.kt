package com.example

import com.example.shell.FsOps
import com.example.shell.NativeBootstrap
import java.io.ByteArrayInputStream
import java.io.ByteArrayOutputStream
import java.io.File
import java.io.IOException
import java.nio.file.Files
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import org.junit.Assert.assertEquals
import org.junit.Assert.assertThrows
import org.junit.Test

class NativeBootstrapTest {
  private val fs =
    object : FsOps {
      override fun symlink(target: String, link: File) {
        Files.createSymbolicLink(link.toPath(), File(target).toPath())
      }

      override fun chmod(file: File, mode: Int) {}

      override fun readlink(file: File): String? = null
    }

  private fun zip(vararg entries: Pair<String, String>): ByteArrayInputStream {
    val out = ByteArrayOutputStream()
    ZipOutputStream(out).use { z ->
      entries.forEach { (name, text) ->
        z.putNextEntry(ZipEntry(name))
        z.write(text.toByteArray())
      }
    }
    return ByteArrayInputStream(out.toByteArray())
  }

  @Test
  fun `unpacks files and links`() {
    val dir = Files.createTempDirectory("b").toFile()
    NativeBootstrap.unpack(zip("bin/dash" to "x", "SYMLINKS.txt" to "dash\u2190./bin/sh\n"), dir, fs)
    assertEquals("x", File(dir, "bin/sh").readText())
  }

  @Test
  fun `rejects paths outside the prefix`() {
    val dir = Files.createTempDirectory("b").toFile()
    assertThrows(IOException::class.java) { NativeBootstrap.unpack(zip("../evil" to "x"), dir, fs) }
  }
}
