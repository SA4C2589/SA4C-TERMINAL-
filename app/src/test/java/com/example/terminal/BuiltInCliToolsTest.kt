package com.example.terminal

import java.io.File
import java.nio.file.Files
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertNotNull
import org.junit.Test

class BuiltInCliToolsTest {

  @Test
  fun `accepts a relative download path inside working directory`() {
    val root = Files.createTempDirectory("curl-output-safe").toFile()

    val target = BuiltInCliTools.resolveDownloadTarget(root, "downloads/archive.zip")

    assertNotNull(target)
    assertEquals(File(root, "downloads/archive.zip").canonicalFile, target)
  }

  @Test
  fun `rejects parent traversal and absolute paths outside working directory`() {
    val root = Files.createTempDirectory("curl-output-traversal").toFile()
    val outside = File(root.parentFile, "curl-outside.txt")

    assertNull(BuiltInCliTools.resolveDownloadTarget(root, "../curl-outside.txt"))
    assertNull(BuiltInCliTools.resolveDownloadTarget(root, outside.absolutePath))
    assertNull(BuiltInCliTools.resolveDownloadTarget(root, "."))
  }

  @Test
  fun `rejects a symlink that points outside working directory`() {
    val root = Files.createTempDirectory("curl-output-symlink").toFile()
    val outside = Files.createTempDirectory("curl-output-external").toFile()
    val link = File(root, "redirect")
    Files.createSymbolicLink(link.toPath(), outside.toPath())

    assertNull(BuiltInCliTools.resolveDownloadTarget(root, "redirect/payload.bin"))
  }
}
