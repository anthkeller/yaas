import 'dart:io';
import 'package:flutter/services.dart';

/// Native Android XR bridge backed by MainActivity.kt (MethodChannel "yaas/android_xr").
/// Allows YAAS running on Samsung Galaxy XR to sideload downloaded APKs directly onto
/// the headset using Android's PackageInstaller / FileProvider without requiring loopback ADB.
class AndroidXrInstaller {
  static const MethodChannel _channel = MethodChannel('yaas/android_xr');

  static Future<Map<String, dynamic>> getEnvironmentInfo() async {
    if (!Platform.isAndroid) {
      return const {};
    }
    final raw = await _channel.invokeMapMethod<String, dynamic>('getEnvironmentInfo');
    return raw ?? const {};
  }

  /// Prompts the user to grant REQUEST_INSTALL_PACKAGES for YAAS in Galaxy XR Settings.
  static Future<void> openInstallPermissionSettings() async {
    if (!Platform.isAndroid) return;
    await _channel.invokeMethod<void>('openInstallPermissionSettings');
  }

  /// Hands a local downloaded APK file path to Android XR's native PackageInstaller UI.
  static Future<bool> installLocalApk(String apkPath) async {
    if (!Platform.isAndroid) {
      throw UnsupportedError('Local PackageInstaller is only available on Android XR.');
    }
    final result = await _channel.invokeMethod<bool>(
      'installLocalApk',
      <String, dynamic>{'apkPath': apkPath},
    );
    return result ?? false;
  }
}
