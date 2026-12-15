package com.example.shell

import android.util.Base64
import org.json.JSONObject
import java.io.ByteArrayOutputStream
import java.io.File
import java.net.HttpURLConnection
import java.net.URL
import java.security.KeyFactory
import java.security.MessageDigest
import java.security.Signature
import java.security.spec.X509EncodedKeySpec

/**
 * Verifies the signed SA4C bootstrap manifest and archive before extraction.
 * Replace the public-key placeholder only with the public key generated for this repository.
 */
object BootstrapVerifier {
  private const val PUBLIC_KEY_PEM = """
-----BEGIN PUBLIC KEY-----
MFkwEwYHKoZIzj0CAQYIKoZIzj0DAQcDQgAEwLWT6Xm8SCx1J0LdawuLhFjkWZR+
sVDl5iz9wQ1z+0hU840qc2MKTJFlNOsWdwFA/MIDd5QBmb5xspyl+0uGcw==
-----END PUBLIC KEY-----
"""
  private const val MAX_MANIFEST = 256 * 1024
  private const val MAX_SIGNATURE = 16 * 1024
  private const val MAX_BOOTSTRAP = 4L * 1024L * 1024L * 1024L

  class VerificationException(message: String) : Exception(message)

  private fun decodePem(): ByteArray {
    val body = PUBLIC_KEY_PEM.lineSequence()
      .filterNot { it.startsWith("-----") || it.isBlank() }
      .joinToString("")
    if (body.contains("REPLACE_WITH")) throw VerificationException("SA4C signing key is not configured")
    return try { Base64.decode(body, Base64.DEFAULT) }
    catch (e: IllegalArgumentException) { throw VerificationException("SA4C signing key is invalid") }
  }

  private fun openHttps(url: String): HttpURLConnection {
    if (!url.startsWith("https://", ignoreCase = true)) {
      throw VerificationException("Only HTTPS bootstrap sources are accepted")
    }
    val connection = URL(url).openConnection() as HttpURLConnection
    connection.connectTimeout = 15_000
    connection.readTimeout = 30_000
    connection.instanceFollowRedirects = false
    if (connection.responseCode !in 200..299) {
      val code = connection.responseCode
      connection.disconnect()
      throw VerificationException("Bootstrap server returned HTTP $code")
    }
    return connection
  }

  private fun readBounded(url: String, limit: Int): ByteArray {
    val connection = openHttps(url)
    try {
      if (connection.contentLengthLong > limit) throw VerificationException("Bootstrap metadata is too large")
      connection.inputStream.use { input ->
        val output = ByteArrayOutputStream()
        val buffer = ByteArray(8 * 1024)
        while (true) {
          val count = input.read(buffer)
          if (count < 0) break
          if (output.size() + count > limit) throw VerificationException("Bootstrap metadata is too large")
          output.write(buffer, 0, count)
        }
        return output.toByteArray()
      }
    } finally {
      connection.disconnect()
    }
  }

  private fun verifySignature(manifest: ByteArray, encodedSignature: String) {
    val key = KeyFactory.getInstance("EC").generatePublic(X509EncodedKeySpec(decodePem()))
    val verifier = Signature.getInstance("SHA256withECDSA")
    verifier.initVerify(key)
    verifier.update(manifest)
    val signature = try { Base64.decode(encodedSignature.trim(), Base64.DEFAULT) }
      catch (e: IllegalArgumentException) { throw VerificationException("Bootstrap signature is malformed") }
    if (!verifier.verify(signature)) throw VerificationException("Bootstrap signature verification failed")
  }

  /** Downloads to a temporary file and returns it only after signature, size and hash checks pass. */
  fun downloadVerified(
    baseUrl: String,
    expectedPackage: String,
    abi: String,
    destination: File,
    onProgress: (Long, Long) -> Unit = { _, _ -> },
  ): File {
    val arch = when {
      abi.startsWith("arm64") -> "aarch64"
      abi.startsWith("armeabi") -> "arm"
      abi == "x86_64" -> "x86_64"
      abi == "x86" -> "i686"
      else -> throw VerificationException("Unsupported device architecture")
    }
    val base = baseUrl.trimEnd('/')
    val manifest = readBounded("$base/bootstrap/manifest.json", MAX_MANIFEST)
    val signature = String(readBounded("$base/bootstrap/manifest.sig", MAX_SIGNATURE), Charsets.UTF_8)
    verifySignature(manifest, signature)

    val json = JSONObject(String(manifest, Charsets.UTF_8))
    if (json.optString("app_package") != expectedPackage) {
      throw VerificationException("Bootstrap package does not match this app")
    }
    val entries = json.optJSONArray("files") ?: throw VerificationException("Bootstrap manifest has no file list")
    val expectedName = "bootstrap-$arch.zip"
    var expectedSize = -1L
    var expectedHash = ""
    for (index in 0 until entries.length()) {
      val item = entries.optJSONObject(index) ?: continue
      if (item.optString("name") == expectedName) {
        expectedSize = item.optLong("size", -1L)
        expectedHash = item.optString("sha256")
        break
      }
    }
    if (expectedSize <= 0L || expectedSize > MAX_BOOTSTRAP ||
      !Regex("(?i)^[0-9a-f]{64}$").matches(expectedHash)) {
      throw VerificationException("Bootstrap manifest entry is invalid")
    }

    destination.parentFile?.let { if (!it.exists() && !it.mkdirs()) throw VerificationException("Cannot create private cache directory") }
    val temporary = File(destination.parentFile, destination.name + ".part")
    temporary.delete()
    val connection = openHttps("$base/bootstrap/$expectedName")
    val digest = MessageDigest.getInstance("SHA-256")
    var received = 0L
    var complete = false
    try {
      if (connection.contentLengthLong >= 0L && connection.contentLengthLong != expectedSize) {
        throw VerificationException("Bootstrap length does not match its signed manifest")
      }
      connection.inputStream.use { input ->
        temporary.outputStream().buffered().use { output ->
          val buffer = ByteArray(64 * 1024)
          while (true) {
            val count = input.read(buffer)
            if (count < 0) break
            received += count
            if (received > expectedSize) throw VerificationException("Bootstrap exceeds its signed size")
            digest.update(buffer, 0, count)
            output.write(buffer, 0, count)
            onProgress(received, expectedSize)
          }
        }
      }
      complete = true
    } finally {
      connection.disconnect()
      if (!complete) temporary.delete()
    }
    val actualHash = digest.digest().joinToString("") { "%02x".format(it) }
    if (received != expectedSize || !actualHash.equals(expectedHash, ignoreCase = true)) {
      temporary.delete()
      throw VerificationException("Bootstrap checksum verification failed")
    }
    destination.delete()
    if (!temporary.renameTo(destination)) {
      temporary.delete()
      throw VerificationException("Could not move verified bootstrap into private storage")
    }
    return destination
  }
}
