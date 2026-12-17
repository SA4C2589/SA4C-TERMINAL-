package com.sa4c.terminal.bootstrap   // <- change to your app's package

import org.json.JSONObject
import java.io.File
import java.io.InputStream
import java.net.HttpURLConnection
import java.net.URL
import java.security.KeyFactory
import java.security.MessageDigest
import java.security.Signature
import java.security.spec.X509EncodedKeySpec
import java.util.Base64

/**
 * Secure bootstrap download:
 *   1. fetch manifest.json + manifest.sig over HTTPS
 *   2. verify the ECDSA P-256 signature with the public key embedded in the app
 *   3. download the zip for this device's ABI, verify size + SHA-256
 *   4. only then hand the file to the extractor (see APP_INTEGRATION.md)
 */
object BootstrapVerifier {

    /** Contents of keys/bootstrap-ec-pub.pem (PEM, with or without header lines). */
    private const val PUBLIC_KEY_PEM = """
-----BEGIN PUBLIC KEY-----
PASTE_YOUR_keys/bootstrap-ec-pub.pem_HERE
-----END PUBLIC KEY-----
"""

    class VerificationException(msg: String) : Exception(msg)

    data class Entry(val name: String, val sha256: String, val size: Long)

    fun abiToArch(abi: String): String = when {
        abi.startsWith("arm64") -> "aarch64"
        abi.startsWith("armeabi") -> "arm"
        abi == "x86_64" -> "x86_64"
        abi == "x86" -> "i686"
        else -> throw VerificationException("unsupported ABI: $abi")
    }

    private fun publicKey() = KeyFactory.getInstance("EC").generatePublic(
        X509EncodedKeySpec(
            Base64.getDecoder().decode(
                PUBLIC_KEY_PEM.lines().filterNot { it.startsWith("-----") || it.isBlank() }.joinToString("")
            )
        )
    )

    fun verifySignature(manifest: ByteArray, sigBase64: String) {
        val sig = Signature.getInstance("SHA256withECDSA")
        sig.initVerify(publicKey())
        sig.update(manifest)
        if (!sig.verify(Base64.getDecoder().decode(sigBase64.trim())))
            throw VerificationException("manifest signature is invalid — refusing to install")
    }

    private fun http(url: String): InputStream {
        require(url.startsWith("https://")) { "https only" }
        val c = URL(url).openConnection() as HttpURLConnection
        c.connectTimeout = 15_000; c.readTimeout = 30_000
        if (c.responseCode != 200) throw VerificationException("HTTP ${c.responseCode} for $url")
        return c.inputStream
    }

    /** Returns the verified zip file. Call from a background thread. */
    fun downloadVerified(baseUrl: String, expectedAppPackage: String, abi: String, dest: File,
                         onProgress: (Long, Long) -> Unit = { _, _ -> }): File {
        val manifestBytes = http("$baseUrl/bootstrap/manifest.json").use { it.readBytes() }
        val sig = http("$baseUrl/bootstrap/manifest.sig").use { String(it.readBytes()) }
        verifySignature(manifestBytes, sig)

        val json = JSONObject(String(manifestBytes))
        if (json.getString("app_package") != expectedAppPackage)
            throw VerificationException("bootstrap was built for another app package")

        val arch = abiToArch(abi)
        val files = json.getJSONArray("files")
        val entry = (0 until files.length()).map { files.getJSONObject(it) }
            .map { Entry(it.getString("name"), it.getString("sha256"), it.getLong("size")) }
            .firstOrNull { it.name == "bootstrap-$arch.zip" }
            ?: throw VerificationException("no bootstrap for $arch")

        val md = MessageDigest.getInstance("SHA-256")
        var done = 0L
        dest.parentFile?.mkdirs()
        http("$baseUrl/bootstrap/${entry.name}").use { input ->
            dest.outputStream().use { out ->
                val buf = ByteArray(64 * 1024)
                while (true) {
                    val n = input.read(buf); if (n < 0) break
                    md.update(buf, 0, n); out.write(buf, 0, n); done += n
                    onProgress(done, entry.size)
                }
            }
        }
        val hex = md.digest().joinToString("") { "%02x".format(it) }
        if (done != entry.size || !hex.equals(entry.sha256, ignoreCase = true)) {
            dest.delete()
            throw VerificationException("checksum mismatch — download discarded")
        }
        return dest
    }
}
