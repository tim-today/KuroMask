package com.kuromask.app

import android.annotation.SuppressLint
import android.os.Build
import android.os.Bundle
import android.webkit.WebChromeClient
import android.webkit.WebView
import android.webkit.WebViewClient
import androidx.appcompat.app.AppCompatActivity

class BrowserActivity : AppCompatActivity() {

    private lateinit var browserWebView: WebView

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        val profileId = intent.getStringExtra("profile_id") ?: "default"
        val profileName = intent.getStringExtra("profile_name") ?: "KuroMask"
        val userAgent = intent.getStringExtra("user_agent") ?: ""
        val startUrl = intent.getStringExtra("start_url")?.ifBlank { "https://pixelscan.net" } ?: "https://pixelscan.net"

        title = "$profileName · KuroMask"

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            try {
                WebView.setDataDirectorySuffix("km_${profileId.replace(Regex("[^a-zA-Z0-9_-]"), "_")}")
            } catch (_: IllegalStateException) {
                // Already initialized in current process
            }
        }

        browserWebView = WebView(this).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.databaseEnabled = true
            if (userAgent.isNotBlank()) {
                settings.userAgentString = userAgent
            }
            webChromeClient = WebChromeClient()
            webViewClient = WebViewClient()
        }
        setContentView(browserWebView)
        browserWebView.loadUrl(startUrl)
    }

    @Deprecated("Deprecated in Java")
    override fun onBackPressed() {
        if (this::browserWebView.isInitialized && browserWebView.canGoBack()) {
            browserWebView.goBack()
        } else {
            @Suppress("DEPRECATION")
            super.onBackPressed()
        }
    }
}
