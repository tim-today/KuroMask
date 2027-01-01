package com.kuromask.app

import android.annotation.SuppressLint
import android.content.Intent
import android.os.Bundle
import android.webkit.JavascriptInterface
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.appcompat.app.AppCompatActivity
import java.net.HttpURLConnection
import java.net.URL
import kotlin.concurrent.thread

class MainActivity : AppCompatActivity() {

    private lateinit var webView: WebView
    private val controlUrl = "http://127.0.0.1:17980"

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val dataDir = filesDir.resolve("kuromask_data").apply { mkdirs() }.absolutePath
        NativeBridge.startControlPlane(dataDir, "127.0.0.1:17980")

        webView = WebView(this).apply {
            fitsSystemWindows = true
            setBackgroundColor(android.graphics.Color.parseColor("#0E0D16"))
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.databaseEnabled = true
            webChromeClient = WebChromeClient()
            webViewClient = WebViewClient()
            addJavascriptInterface(AndroidHostBridge(), "KuroMaskAndroid")
        }
        setContentView(webView)

        waitForControlPlaneAndLoad()
    }

    private fun waitForControlPlaneAndLoad() {
        thread {
            repeat(40) {
                try {
                    val conn = URL("$controlUrl/api/v1/health").openConnection() as HttpURLConnection
                    conn.connectTimeout = 300
                    conn.readTimeout = 300
                    if (conn.responseCode == 200) {
                        runOnUiThread { webView.loadUrl(controlUrl) }
                        return@thread
                    }
                } catch (_: Exception) {
                }
                Thread.sleep(150)
            }
            runOnUiThread { webView.loadUrl(controlUrl) }
        }
    }

    inner class AndroidHostBridge {
        @JavascriptInterface
        fun openIsolatedBrowser(
            profileId: String,
            profileName: String,
            userAgent: String,
            startUrl: String,
            proxyBridgeAddr: String,
            acceptLanguage: String
        ) {
            val intent = Intent(this@MainActivity, BrowserActivity::class.java).apply {
                putExtra("profile_id", profileId)
                putExtra("profile_name", profileName)
                putExtra("user_agent", userAgent)
                putExtra("start_url", startUrl)
                putExtra("proxy_bridge_addr", proxyBridgeAddr)
                putExtra("accept_language", acceptLanguage)
            }
            startActivity(intent)
        }
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (this::webView.isInitialized && webView.canGoBack()) {
            webView.goBack()
        } else {
            @Suppress("DEPRECATION")
            super.onBackPressed()
        }
    }
}
