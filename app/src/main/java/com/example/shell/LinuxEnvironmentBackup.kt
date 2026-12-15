package com.example.shell

import android.content.Context
import android.net.Uri
import java.io.File
import java.io.IOException

/**
 * Imports and exports only the selected app-managed Linux rootfs.
 * Shared home files are deliberately excluded from these archives.
 */
class LinuxEnvironmentBackup(
  private val context: Context,
  private val installer: LinuxInstaller,
) {
  fun export(distro: Distro, destination: Uri) {
    val root = checkedRootfs(distro)
    val requiredSpace = InstallSafety.directorySizeBytes(root) + 32L * 1024L * 1024L
    if (context.cacheDir.usableSpace < requiredSpace) {
      throw IOException("Not enough temporary storage to safely create this backup.")
    }

    val script = File(installer.binDir, "sa4c-backup")
    if (!script.isFile) throw IOException("SA4C backup helper is not installed yet.")
    val archive = File(context.cacheDir, "sa4c-${distro.id}-backup.tar.gz")
    if (archive.exists() && !archive.delete()) throw IOException("Could not prepare a temporary backup file.")

    try {
      val process = ProcessBuilder("/system/bin/sh", script.absolutePath, distro.id, archive.absolutePath)
        .redirectErrorStream(true)
        .apply {
          environment()["SA4C_PREFIX"] = installer.prefixDir.absolutePath
          environment()["HOME"] = installer.homeDir.absolutePath
          environment()["PATH"] = "/system/bin:/system/xbin:/vendor/bin"
        }
        .start()
      val output = process.inputStream.bufferedReader().use { it.readText() }
      val exitCode = process.waitFor()
      if (exitCode != 0 || !archive.isFile || archive.length() == 0L) {
        throw IOException(output.lineSequence().lastOrNull { it.isNotBlank() } ?: "Backup creation failed.")
      }

      val target = context.contentResolver.openOutputStream(destination, "w")
        ?: throw IOException("Could not open the selected backup destination.")
      target.use { out -> archive.inputStream().use { input -> input.copyTo(out, 64 * 1024) } }
    } finally {
      archive.delete()
    }
  }

  fun restore(distro: Distro, source: Uri) {
    val parent = File(context.filesDir, "distro").canonicalFile
    val root = checkedRootfs(distro)
    val staging = File(parent, "${distro.id}.restore-staging")
    val preserved = File(parent, "${distro.id}.pre-restore-backup")
    if (preserved.exists()) {
      throw IOException("A previous recovery backup already exists. Preserve it before importing another backup.")
    }

    staging.deleteRecursively()
    if (!staging.mkdirs() && !staging.isDirectory) {
      throw IOException("Could not create the restore staging directory.")
    }

    try {
      val input = context.contentResolver.openInputStream(source)
        ?: throw IOException("Could not open the selected backup file.")
      input.use {
        TarGz.extract(
          input = it,
          destDir = staging,
          fs = AndroidFs,
          maxEntries = 500_000,
          maxEntryBytes = 16L * 1024L * 1024L * 1024L,
          maxExpandedBytes = 64L * 1024L * 1024L * 1024L,
        )
      }
      val marker = File(staging, ".sa4c-installed")
      if (AndroidFs.readlink(marker) != null || !marker.isFile ||
        !marker.canonicalFile.toPath().startsWith(staging.canonicalFile.toPath())
      ) {
        throw IOException("The selected archive is not a valid SA4C environment backup.")
      }
      validateDistroIdentity(distro, staging)

      if (root.exists() && !root.renameTo(preserved)) {
        throw IOException("Could not preserve the current Linux environment; import was cancelled.")
      }
      if (!staging.renameTo(root)) {
        if (preserved.exists() && !preserved.renameTo(root)) {
          throw IOException("Could not activate the imported environment or recover the previous one.")
        }
        throw IOException("Could not activate the imported environment; the previous environment was restored.")
      }
    } catch (e: Exception) {
      staging.deleteRecursively()
      throw e
    }
  }

  private fun validateDistroIdentity(distro: Distro, staging: File) {
    val release = File(staging, "etc/os-release")
    if (AndroidFs.readlink(release) != null || !release.isFile ||
      !release.canonicalFile.toPath().startsWith(staging.canonicalFile.toPath())
    ) {
      throw IOException("Backup is missing a safe Linux distribution identity file.")
    }
    val values = release.readLines().mapNotNull { line ->
      val key = line.substringBefore('=', "")
      if (key == "ID") key to line.substringAfter('=', "").trim().trim('"', '\'') else null
    }.toMap()
    val id = values["ID"]?.lowercase()
    val expected = when (distro) {
      Distro.ALPINE -> setOf("alpine")
      Distro.UBUNTU -> setOf("ubuntu")
      Distro.DEBIAN -> setOf("debian")
      Distro.KALI -> setOf("kali")
    }
    if (id !in expected) {
      throw IOException("This archive is not a ${distro.title} backup (detected: ${id ?: "unknown"}).")
    }
  }

  private fun checkedRootfs(distro: Distro): File {
    val parent = File(context.filesDir, "distro").canonicalFile
    val root = installer.rootfsDir(distro).canonicalFile
    if (root.parentFile != parent || !File(root, ".sa4c-installed").isFile) {
      throw IOException("${distro.title} is not installed as an app-managed SA4C environment.")
    }
    return root
  }
}
