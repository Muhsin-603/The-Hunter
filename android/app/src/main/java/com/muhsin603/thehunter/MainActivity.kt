package com.muhsin603.thehunter

import android.annotation.SuppressLint
import android.content.Context
import android.content.Intent
import android.graphics.Color
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.view.View
import android.view.WindowInsets
import android.view.WindowInsetsController
import android.webkit.WebResourceError
import android.webkit.WebResourceRequest
import android.webkit.WebResourceResponse
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.activity.OnBackPressedCallback
import androidx.appcompat.app.AlertDialog
import androidx.appcompat.app.AppCompatActivity
import androidx.webkit.WebViewAssetLoader
import org.json.JSONObject
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

/**
 * Minimal Kotlin WebView shell for The Hunter.
 *
 * - Loads the live GitHub Pages site so web/WASM updates arrive silently via web/sw.js (network-first).
 * - Falls back to bundled assets/web/ via WebViewAssetLoader if offline on first launch.
 * - Checks shell-version.json once per launch and only prompts for an APK update when
 *   BuildConfig.SHELL_VERSION is lower than minShellVersion.
 */
class MainActivity : AppCompatActivity() {

    private lateinit var gameWebView: WebView
    private lateinit var offlineAssetLoader: WebViewAssetLoader
    private val versionCheckExecutor = Executors.newSingleThreadExecutor()
    private var loadedOfflineFallback = false

    companion object {
        private const val LIVE_GAME_URL = "https://muhsin-603.github.io/The-Hunter/"
        private const val SHELL_VERSION_URL = "https://muhsin-603.github.io/The-Hunter/shell-version.json"
        private const val OFFLINE_FALLBACK_URL = "https://appassets.androidplatform.net/assets/web/index.html"
        private const val SHELL_USER_AGENT_MARKER = "TheHunterAndroid"
        private const val DEFAULT_RELEASE_URL = "https://github.com/Muhsin-603/The-Hunter/releases/latest"
        private const val VERSION_CHECK_TIMEOUT_MS = 4000
    }

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        offlineAssetLoader = WebViewAssetLoader.Builder()
            .addPathHandler("/assets/", WebViewAssetLoader.AssetsPathHandler(this))
            .build()

        gameWebView = WebView(this).apply {
            setBackgroundColor(Color.parseColor("#0c0c0e"))
            isVerticalScrollBarEnabled = false
            isHorizontalScrollBarEnabled = false
            overScrollMode = View.OVER_SCROLL_NEVER

            settings.apply {
                javaScriptEnabled = true
                domStorageEnabled = true
                databaseEnabled = true
                cacheMode = WebSettings.LOAD_DEFAULT
                mediaPlaybackRequiresUserGesture = false
                mixedContentMode = WebSettings.MIXED_CONTENT_NEVER_ALLOW
                useWideViewPort = true
                loadWithOverviewMode = true
                setSupportZoom(false)
                builtInZoomControls = false
                displayZoomControls = false
                userAgentString = "$userAgentString $SHELL_USER_AGENT_MARKER/${BuildConfig.SHELL_VERSION}"
            }

            webViewClient = object : WebViewClient() {
                override fun shouldInterceptRequest(
                    view: WebView,
                    request: WebResourceRequest
                ): WebResourceResponse? {
                    return offlineAssetLoader.shouldInterceptRequest(request.url)
                }

                override fun onReceivedError(
                    view: WebView,
                    request: WebResourceRequest,
                    error: WebResourceError
                ) {
                    if (request.isForMainFrame && !loadedOfflineFallback) {
                        loadBundledOfflineFallback()
                    }
                }
            }
        }

        setContentView(gameWebView)
        applyImmersiveFullscreen()
        registerBackHandler()

        if (isNetworkAvailable()) {
            gameWebView.loadUrl(LIVE_GAME_URL)
            checkForRequiredShellUpdate()
        } else {
            loadBundledOfflineFallback()
        }
    }

    private fun loadBundledOfflineFallback() {
        loadedOfflineFallback = true
        gameWebView.loadUrl(OFFLINE_FALLBACK_URL)
    }

    private fun registerBackHandler() {
        onBackPressedDispatcher.addCallback(this, object : OnBackPressedCallback(true) {
            override fun handleOnBackPressed() {
                // Route hardware Back to Escape so menus go back / gameplay pauses cleanly.
                gameWebView.evaluateJavascript(
                    "window.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }));",
                    null
                )
            }
        })
    }

    private fun isNetworkAvailable(): Boolean {
        val connectivityManager =
            getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager ?: return false
        val activeNetwork = connectivityManager.activeNetwork ?: return false
        val capabilities = connectivityManager.getNetworkCapabilities(activeNetwork) ?: return false
        return capabilities.hasCapability(NetworkCapabilities.NET_CAPABILITY_INTERNET)
    }

    private fun checkForRequiredShellUpdate() {
        versionCheckExecutor.execute {
            try {
                val connection = (URL(SHELL_VERSION_URL).openConnection() as HttpURLConnection).apply {
                    connectTimeout = VERSION_CHECK_TIMEOUT_MS
                    readTimeout = VERSION_CHECK_TIMEOUT_MS
                    requestMethod = "GET"
                    useCaches = false
                }
                if (connection.responseCode == HttpURLConnection.HTTP_OK) {
                    val responseBody = connection.inputStream.bufferedReader().use { it.readText() }
                    val json = JSONObject(responseBody)
                    val minimumShellVersion = json.optInt("minShellVersion", BuildConfig.SHELL_VERSION)
                    val releaseUrl = json.optString("releaseUrl", DEFAULT_RELEASE_URL)
                        .ifBlank { DEFAULT_RELEASE_URL }
                    if (BuildConfig.SHELL_VERSION < minimumShellVersion) {
                        runOnUiThread {
                            if (!isFinishing && !isDestroyed) {
                                showShellUpdateDialog(releaseUrl)
                            }
                        }
                    }
                }
                connection.disconnect()
            } catch (_: Exception) {
                // Ignore version check failures silently when offline or unreachable.
            }
        }
    }

    private fun showShellUpdateDialog(releaseUrl: String) {
        AlertDialog.Builder(this)
            .setTitle("Update Available")
            .setMessage("A newer version of The Hunter APK is required for the latest app features.")
            .setPositiveButton("Update APK") { _, _ ->
                startActivity(Intent(Intent.ACTION_VIEW, Uri.parse(releaseUrl)))
            }
            .setNegativeButton("Later", null)
            .show()
    }

    private fun applyImmersiveFullscreen() {
        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.R) {
            window.setDecorFitsSystemWindows(false)
            window.insetsController?.let { controller ->
                controller.hide(WindowInsets.Type.statusBars() or WindowInsets.Type.navigationBars())
                controller.systemBarsBehavior =
                    WindowInsetsController.BEHAVIOR_SHOW_TRANSIENT_BARS_BY_SWIPE
            }
        } else {
            @Suppress("DEPRECATION")
            window.decorView.systemUiVisibility = (
                View.SYSTEM_UI_FLAG_IMMERSIVE_STICKY
                    or View.SYSTEM_UI_FLAG_FULLSCREEN
                    or View.SYSTEM_UI_FLAG_HIDE_NAVIGATION
                    or View.SYSTEM_UI_FLAG_LAYOUT_FULLSCREEN
                    or View.SYSTEM_UI_FLAG_LAYOUT_HIDE_NAVIGATION
                    or View.SYSTEM_UI_FLAG_LAYOUT_STABLE
                )
        }
    }

    override fun onWindowFocusChanged(hasFocus: Boolean) {
        super.onWindowFocusChanged(hasFocus)
        if (hasFocus) {
            applyImmersiveFullscreen()
        }
    }

    override fun onResume() {
        super.onResume()
        gameWebView.onResume()
        applyImmersiveFullscreen()
    }

    override fun onPause() {
        gameWebView.onPause()
        super.onPause()
    }

    override fun onDestroy() {
        versionCheckExecutor.shutdownNow()
        gameWebView.destroy()
        super.onDestroy()
    }
}
