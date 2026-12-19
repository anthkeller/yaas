package io.github.anthkeller.yaas.xr

import android.content.Intent
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.system.Os
import androidx.core.content.FileProvider
import io.flutter.embedding.android.FlutterActivity
import io.flutter.embedding.engine.FlutterEngine
import io.flutter.plugin.common.MethodChannel
import java.io.File

class MainActivity : FlutterActivity() {
    companion object {
        private const val CHANNEL = "yaas/android_xr"
    }

    override fun onCreate(savedInstanceState: Bundle?) {
        // Inject Android paths into process env BEFORE Flutter & Rinf boot the Rust hub crate.
        // Prevents dirs::data_dir() from panicking and lets utils.rs execute lib*.so tools.
        val dataDir = File(applicationContext.filesDir, "yaas_data").apply { mkdirs() }
        val cacheDir = File(applicationContext.cacheDir, "yaas_cache").apply { mkdirs() }
        val nativeLibDir = applicationContext.applicationInfo.nativeLibraryDir

        try {
            Os.setenv("YAAS_DATA_DIR", dataDir.absolutePath, true)
            Os.setenv("YAAS_CACHE_DIR", cacheDir.absolutePath, true)
            Os.setenv("YAAS_NATIVE_LIB_DIR", nativeLibDir, true)
            Os.setenv("HOME", dataDir.absolutePath, true)
            Os.setenv("TMPDIR", cacheDir.absolutePath, true)
            Os.setenv("YAAS_INSTALL_MODE", "hybrid", true)
        } catch (_: Throwable) {
            // Best-effort env injection
        }

        super.onCreate(savedInstanceState)
    }

    override fun configureFlutterEngine(flutterEngine: FlutterEngine) {
        super.configureFlutterEngine(flutterEngine)

        MethodChannel(flutterEngine.dartExecutor.binaryMessenger, CHANNEL)
            .setMethodCallHandler { call, result ->
                when (call.method) {
                    "getEnvironmentInfo" -> {
                        result.success(
                            mapOf(
                                "dataDir" to File(applicationContext.filesDir, "yaas_data").absolutePath,
                                "cacheDir" to File(applicationContext.cacheDir, "yaas_cache").absolutePath,
                                "nativeLibDir" to applicationContext.applicationInfo.nativeLibraryDir,
                                "sdkInt" to Build.VERSION.SDK_INT,
                                "abi" to (Build.SUPPORTED_ABIS.firstOrNull() ?: "arm64-v8a"),
                                "canRequestPackageInstalls" to packageManager.canRequestPackageInstalls(),
                                "installMode" to "hybrid",
                            )
                        )
                    }

                    "openInstallPermissionSettings" -> {
                        val intent = Intent(
                            Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                            Uri.parse("package:$packageName")
                        ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        startActivity(intent)
                        result.success(true)
                    }

                    "installLocalApk" -> {
                        val apkPath = call.argument<String>("apkPath")
                        if (apkPath.isNullOrBlank()) {
                            result.error("INVALID_PATH", "apkPath argument is required", null)
                            return@setMethodCallHandler
                        }
                        val apkFile = File(apkPath)
                        if (!apkFile.exists()) {
                            result.error("FILE_NOT_FOUND", "APK does not exist: $apkPath", null)
                            return@setMethodCallHandler
                        }
                        if (!packageManager.canRequestPackageInstalls()) {
                            val settingsIntent = Intent(
                                Settings.ACTION_MANAGE_UNKNOWN_APP_SOURCES,
                                Uri.parse("package:$packageName")
                            ).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                            startActivity(settingsIntent)
                            result.error(
                                "PERMISSION_REQUIRED",
                                "Grant 'Install unknown apps' for YAAS XR on Galaxy XR, then retry.",
                                null
                            )
                            return@setMethodCallHandler
                        }

                        val apkUri = FileProvider.getUriForFile(
                            this,
                            "${applicationContext.packageName}.fileprovider",
                            apkFile
                        )
                        val installIntent = Intent(Intent.ACTION_VIEW).apply {
                            setDataAndType(apkUri, "application/vnd.android.package-archive")
                            addFlags(Intent.FLAG_GRANT_READ_URI_PERMISSION)
                            addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
                        }
                        startActivity(installIntent)
                        result.success(true)
                    }

                    else -> result.notImplemented()
                }
            }
    }
}
