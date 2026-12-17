package com.example.data

import java.io.File
import java.io.IOException

/** Resolves an export source without allowing it to escape the app-managed home directory. */
internal object SafExportPathPolicy {
  fun source(homeDir: File, relativePath: String): File? {
    if (relativePath.isBlank()) return null
    val base = homeDir.canonicalFile
    val candidate = File(base, relativePath).canonicalFile
    if (!CanonicalPathPolicy.isWithin(base, candidate)) return null
    if (!candidate.isFile || !candidate.canRead()) return null
    return candidate
  }
}

/**
 * Exports a source file to a newly-created SAF document. If the provider cannot
 * open or finish the output stream, the incomplete document is deleted best-effort.
 */
internal object SafExportFileWriter {
  fun copy(
    source: File,
    openOutput: () -> java.io.OutputStream?,
    deleteDestination: () -> Unit,
  ): Boolean {
    return try {
      val output = openOutput() ?: throw IOException("Unable to open SAF export output stream.")
      output.use { out ->
        source.inputStream().use { input -> input.copyTo(out) }
        out.flush()
      }
      true
    } catch (_: Exception) {
      runCatching { deleteDestination() }
      false
    }
  }
}
