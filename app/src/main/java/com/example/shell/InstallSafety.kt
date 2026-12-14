package com.example.shell

import java.io.File
import java.io.IOException

/** Pure preflight and checksum rules shared by the installer and JVM tests. */
object InstallSafety {
  private const val BYTES_PER_MB = 1024L * 1024L

  fun storageError(usableBytes: Long, requiredMb: Long): String? {
    if (requiredMb <= 0L) return "Invalid storage requirement."
    val requiredBytes = requiredMb * BYTES_PER_MB
    if (usableBytes < requiredBytes) {
      val availableMb = usableBytes.coerceAtLeast(0L) / BYTES_PER_MB
      return "Not enough free storage: need about $requiredMb MB, available about $availableMb MB."
    }
    return null
  }

  fun isValidSha256(value: String?): Boolean =
    value != null && Regex("^[0-9a-fA-F]{64}$").matches(value)

  /**
   * Replace a rootfs only after staging extraction and configuration have succeeded.
   * The staging and target directories must share a parent/filesystem for rename to be atomic.
   */
  @Throws(IOException::class)
  fun replaceDirectoryAtomically(staging: File, target: File, backup: File) {
    val parent = target.parentFile ?: throw IOException("Rootfs target has no parent directory.")
    if (staging.parentFile?.canonicalFile != parent.canonicalFile ||
      backup.parentFile?.canonicalFile != parent.canonicalFile
    ) {
      throw IOException("Rootfs staging and backup must be beside the target.")
    }

    if (backup.exists() && !target.exists()) {
      if (!backup.renameTo(target)) throw IOException("Could not restore the previous Linux environment.")
    } else if (backup.exists()) {
      backup.deleteRecursively()
    }

    if (target.exists() && !target.renameTo(backup)) {
      throw IOException("Could not preserve the previous Linux environment.")
    }

    if (!staging.renameTo(target)) {
      if (backup.exists()) backup.renameTo(target)
      throw IOException("Could not activate the new Linux environment; previous data was restored when possible.")
    }

    backup.deleteRecursively()
  }

  /** Restore a preserved environment after an interrupted/failed replacement. */
  fun restoreBackupIfNeeded(target: File, backup: File) {
    if (!target.exists() && backup.exists()) backup.renameTo(target)
  }

  /** Rejects absolute archive paths and any path containing a parent-directory segment. */
  fun isSafeArchiveEntry(name: String): Boolean {
    if (name.isBlank() || name.startsWith("/")) return false
    val normalized = name.removePrefix("./")
    return normalized.split('/').none { it == ".." }
  }

  /** Returns the size of regular files below an app-managed environment directory. */
  fun directorySizeBytes(root: File): Long {
    if (!root.exists() || !root.isDirectory) return 0L
    return root.walkTopDown().filter { it.isFile }.sumOf { it.length() }
  }
}
