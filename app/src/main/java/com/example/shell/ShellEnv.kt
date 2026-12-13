package com.example.shell

import android.content.Context
import java.io.File

/** Environment shared by terminal tabs, boot scripts and the bootstrap second stage. */
object ShellEnv {
  private val PASSTHROUGH =
    listOf(
      "ANDROID_ROOT", "ANDROID_DATA", "ANDROID_RUNTIME_ROOT", "ANDROID_ART_ROOT",
      "ANDROID_I18N_ROOT", "ANDROID_TZDATA_ROOT", "BOOTCLASSPATH", "DEX2OATBOOTCLASSPATH",
      "EXTERNAL_STORAGE",
    )

  /** Native binaries are compiled for /data/data/<package>, so use that spelling of the path. */
  fun filesDir(ctx: Context) = File("/data/data/${ctx.packageName}/files")

  fun build(ctx: Context, native: Boolean = NativeBootstrap.isInstalled(filesDir(ctx))): Array<String> {
    val files = filesDir(ctx)
    val sa4c = File(files, "sa4c").path
    val prefix = if (native) NativeBootstrap.prefix(files).path else sa4c
    val home = File(files, "home").path
    val tmp = "$prefix/tmp"
    val system = "/system/bin:/system/xbin:/vendor/bin"
    val env =
      mutableListOf(
        "HOME=$home",
        "PREFIX=$prefix",
        "SA4C_PREFIX=$sa4c",
        "TMPDIR=$tmp",
        "PROOT_TMP_DIR=$tmp",
        "PROOT_NO_SECCOMP=1",
        "PATH=$sa4c/api:" + (if (native) "$prefix/bin:" else "") + "$sa4c/bin:$system",
        "TERM=xterm-256color",
        "COLORTERM=truecolor",
        "LANG=en_US.UTF-8",
        "SHELL=" + if (native) "$prefix/bin/bash" else "/system/bin/sh",
        "ENV=$home/.mkshrc",
        "USER=sa4c",
      )
    if (native) {
      // Keeps `pkg` on this app's own repository instead of the official com.termux mirrors.
      env += "TERMUX_PKG_NO_MIRROR_SELECT=true"
      listOf("libtermux-exec-ld-preload.so", "libtermux-exec.so")
        .map { File("$prefix/lib/$it") }
        .firstOrNull { it.exists() }
        ?.let { env += "LD_PRELOAD=${it.path}" }
    }
    for (name in PASSTHROUGH) System.getenv(name)?.let { env += "$name=$it" }
    return env.toTypedArray()
  }
}
