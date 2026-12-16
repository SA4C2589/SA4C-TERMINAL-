package com.example.terminal

/**
 * Pure state policy for the optional Shizuku integration.
 *
 * This model deliberately does not infer service availability or authorization.
 * A future Android adapter must supply fresh observations from the documented API.
 */
internal enum class ShizukuConnectionState {
  NOT_INSTALLED_OR_UNAVAILABLE,
  SERVICE_AVAILABLE,
  AUTHORIZATION_REQUIRED,
  AUTHORIZED,
  CONNECTED,
  DISCONNECTED,
  UNSUPPORTED,
  ERROR,
}

internal object ShizukuConnectionStatePolicy {
  fun resolve(
    serviceAvailable: Boolean,
    supported: Boolean = true,
    permissionGranted: Boolean = false,
    binderAlive: Boolean = false,
    wasConnected: Boolean = false,
    hasError: Boolean = false,
  ): ShizukuConnectionState {
    if (!supported) return ShizukuConnectionState.UNSUPPORTED
    if (hasError) return ShizukuConnectionState.ERROR
    if (!serviceAvailable) {
      return if (wasConnected) {
        ShizukuConnectionState.DISCONNECTED
      } else {
        ShizukuConnectionState.NOT_INSTALLED_OR_UNAVAILABLE
      }
    }
    if (!permissionGranted) return ShizukuConnectionState.AUTHORIZATION_REQUIRED
    if (binderAlive) return ShizukuConnectionState.CONNECTED
    if (wasConnected) return ShizukuConnectionState.DISCONNECTED
    return ShizukuConnectionState.AUTHORIZED
  }
}
