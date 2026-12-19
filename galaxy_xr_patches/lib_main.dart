// Patch for main() in lib/main.dart
// Guards desktop-only plugins (DesktopWindow, FilePicker entitlements) so Android XR boots cleanly,
// enables VideoPlayerMediaKit on Android, and logs Galaxy XR runtime paths.

import 'dart:io';
import 'services/android_xr_installer.dart';

bool get _isDesktop =>
    Platform.isWindows || Platform.isLinux || Platform.isMacOS;

void main() async {
  WidgetsFlutterBinding.ensureInitialized();
  _installStartupHooks();

  try {
    if (_isDesktop) {
      await FilePicker.skipEntitlementsChecks();
      await DesktopWindow.setMinWindowSize(const Size(800, 650));
    }

    VideoPlayerMediaKit.ensureInitialized(
      android: true,
      macOS: true,
      windows: true,
      linux: true,
    );

    if (Platform.isAndroid) {
      final envInfo = await AndroidXrInstaller.getEnvironmentInfo();
      debugPrint('[YAAS XR] Android environment: $envInfo');
    }

    // Continue with existing initializeRust(assignRustSignal) and runApp(const YaasApp())
  } catch (error, stack) {
    debugPrint('[YAAS XR] Startup initialization error: $error\n$stack');
    rethrow;
  }
}
