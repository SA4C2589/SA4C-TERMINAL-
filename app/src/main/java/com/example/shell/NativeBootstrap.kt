package com.example.shell

import java.io.File
import java.io.IOException
import java.io.InputStream
import java.util.zip.ZipInputStream

/**
 * Native Termux userland (no proot). The bootstrap zip is built from termux-packages for this
 * app's own package name by .github/workflows/build-packages.yml and shipped in the APK assets.
 */
object NativeBootstrap {
  const val ASSET = "bootstrap-aarch64.zip"
  const val ABI = "arm64-v8a"
  private const val SECOND_STAGE = "etc/termux/termux-bootstrap/second-stage/termux-bootstrap-second-stage.sh"

  fun prefix(filesDir: File) = File(filesDir, "usr")

  fun isInstalled(filesDir: File) = File(prefix(filesDir), ".sa4c-native").exists()

  private fun isExecutable(name: String) =
    name.startsWith("bin/") || name.startsWith("libexec") || name.startsWith("lib/apt/") || name == SECOND_STAGE

  /** Unpacks a bootstrap zip into the empty directory [dest], including the links in SYMLINKS.txt. */
  fun unpack(input: InputStream, dest: File, fs: FsOps) {
    val root = dest.canonicalFile.apply { mkdirs() }
    fun resolve(name: String): File {
      val f = File(root, name.removePrefix("./")).canonicalFile
      if (!f.path.startsWith(root.path + File.separator)) throw IOException("Unsafe path in bootstrap: $name")
      return f
    }
    val links = mutableListOf<Pair<String, String>>()
    ZipInputStream(input).use { zip ->
      while (true) {
        val entry = zip.nextEntry ?: break
        if (entry.name == "SYMLINKS.txt") {
          zip.readBytes().toString(Charsets.UTF_8).lineSequence().filter { it.isNotBlank() }.forEach { line ->
            val parts = line.split("\u2190")
            if (parts.size != 2) throw IOException("Bad symlink line: $line")
            links += parts[0] to parts[1]
          }
          continue
        }
        val out = resolve(entry.name)
        if (entry.isDirectory) {
          out.mkdirs()
          continue
        }
        out.parentFile?.mkdirs()
        out.outputStream().use { zip.copyTo(it) }
        fs.chmod(out, if (isExecutable(entry.name.removePrefix("./"))) 0x1C0 else 0x180) // 0700 / 0600
      }
    }
    if (links.isEmpty()) throw IOException("Bootstrap has no SYMLINKS.txt")
    // Links go in last so that no file above can be written through one of them.
    for ((target, name) in links) {
      val link = File(root, name.removePrefix("./"))
      resolve(link.parent!!.removePrefix(root.path).trimStart('/') + "/x")
      link.parentFile?.mkdirs()
      fs.symlink(target, link)
    }
  }

  /** Blocking. Replaces any previous prefix, then runs Termux's second stage (package postinst). */
  fun install(filesDir: File, input: InputStream, env: Array<String>) {
    val staging = File(filesDir, "usr-staging")
    val prefix = prefix(filesDir)
    staging.deleteRecursively()
    unpack(input, staging, AndroidFs)
    prefix.deleteRecursively()
    if (!staging.renameTo(prefix)) throw IOException("Could not move the bootstrap into place.")
    File(prefix, "tmp").mkdirs()
    val log = File(filesDir, "bootstrap.log")
    val pb = ProcessBuilder(File(prefix, SECOND_STAGE).path)
    pb.environment().clear()
    env.forEach { pb.environment()[it.substringBefore('=')] = it.substringAfter('=') }
    pb.redirectErrorStream(true).redirectOutput(log)
    val code = pb.start().waitFor()
    if (code != 0) throw IOException("Second stage failed ($code): " + log.readText().takeLast(400))
    File(prefix, ".sa4c-native").writeText("ok\n")
  }
}
