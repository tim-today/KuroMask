package com.kuromask.app

import android.annotation.SuppressLint
import android.graphics.Color
import android.os.Build
import android.os.Bundle
import android.text.InputType
import android.view.Gravity
import android.view.inputmethod.EditorInfo
import android.webkit.CookieManager
import android.webkit.WebChromeClient
import android.webkit.WebSettings
import android.webkit.WebView
import android.webkit.WebViewClient
import android.widget.Button
import android.widget.EditText
import android.widget.LinearLayout
import android.widget.TextView
import androidx.appcompat.app.AppCompatActivity
import androidx.webkit.ProxyConfig
import androidx.webkit.ProxyController
import androidx.webkit.WebViewFeature
import java.net.HttpURLConnection
import java.net.URL
import java.net.URLEncoder
import kotlin.concurrent.thread

class BrowserActivity : AppCompatActivity() {

    private lateinit var browserWebView: WebView
    private lateinit var urlInput: EditText
    private var profileId: String = "default"
    private var proxyApplied: Boolean = false
    private var acceptLanguage: String = ""

    @SuppressLint("SetJavaScriptEnabled")
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)

        profileId = intent.getStringExtra("profile_id") ?: "default"
        val profileName = intent.getStringExtra("profile_name") ?: "KuroMask"
        val userAgent = intent.getStringExtra("user_agent") ?: ""
        val startUrl = intent.getStringExtra("start_url")?.ifBlank { "https://pixelscan.net" } ?: "https://pixelscan.net"
        val proxyBridgeAddr = intent.getStringExtra("proxy_bridge_addr") ?: ""
        acceptLanguage = intent.getStringExtra("accept_language") ?: ""

        title = "$profileName · KuroMask"

        if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
            try {
                WebView.setDataDirectorySuffix("km_${profileId.replace(Regex("[^a-zA-Z0-9_-]"), "_")}")
            } catch (_: IllegalStateException) {
                // Already initialized in current process
            }
        }

        val root = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(Color.parseColor("#0E0D16"))
        }

        // Compact dark address toolbar matching KuroMask Studio
        val topBar = LinearLayout(this).apply {
            orientation = LinearLayout.HORIZONTAL
            gravity = Gravity.CENTER_VERTICAL
            setBackgroundColor(Color.parseColor("#13121B"))
            setPadding(12, 10, 12, 10)
        }

        val btnBack = makeNavBtn("←") { if (browserWebView.canGoBack()) browserWebView.goBack() }
        val btnReload = makeNavBtn("↻") { browserWebView.reload() }
        val btnClose = makeNavBtn("✕") { finish() }

        urlInput = EditText(this).apply {
            setText(startUrl)
            setTextColor(Color.parseColor("#E6E4F0"))
            setHintTextColor(Color.parseColor("#8A889E"))
            setBackgroundColor(Color.parseColor("#1F1F28"))
            textSize = 13f
            isSingleLine = true
            inputType = InputType.TYPE_CLASS_TEXT or InputType.TYPE_TEXT_VARIATION_URI
            imeOptions = EditorInfo.IME_ACTION_GO
            setPadding(18, 12, 18, 12)
            setOnEditorActionListener { _, actionId, _ ->
                if (actionId == EditorInfo.IME_ACTION_GO || actionId == EditorInfo.IME_ACTION_DONE) {
                    navigateTo(text.toString())
                    true
                } else {
                    false
                }
            }
        }

        val badge = TextView(this).apply {
            text = if (proxyBridgeAddr.isNotBlank()) "● $profileName" else profileName
            setTextColor(Color.parseColor(if (proxyBridgeAddr.isNotBlank()) "#10B981" else "#C4C0FF"))
            textSize = 11f
            setPadding(14, 4, 14, 6)
            setBackgroundColor(Color.parseColor("#13121B"))
        }

        topBar.addView(btnBack)
        topBar.addView(btnReload)
        topBar.addView(urlInput, LinearLayout.LayoutParams(0, LinearLayout.LayoutParams.WRAP_CONTENT, 1f).apply {
            setMargins(8, 0, 8, 0)
        })
        topBar.addView(btnClose)

        browserWebView = WebView(this).apply {
            settings.javaScriptEnabled = true
            settings.domStorageEnabled = true
            settings.databaseEnabled = true
            settings.useWideViewPort = true
            settings.loadWithOverviewMode = true
            settings.mixedContentMode = WebSettings.MIXED_CONTENT_COMPATIBILITY_MODE
            // Never apply desktop (macOS/Windows/Linux) User-Agent on Android WebView —
            // cross-OS UA mismatch triggers immediate Masking & Automation detection on PixelScan.
            // Keep real Android Chromium UA and only strip "; wv)" marker when needed.
            val nativeUa = settings.userAgentString ?: ""
            if (userAgent.isNotBlank() && userAgent.contains("Android", ignoreCase = true)) {
                settings.userAgentString = userAgent
            } else if (nativeUa.contains("; wv)")) {
                settings.userAgentString = nativeUa.replace("; wv)", ")")
            }
            CookieManager.getInstance().setAcceptCookie(true)
            CookieManager.getInstance().setAcceptThirdPartyCookies(this, true)
            webChromeClient = WebChromeClient()
            webViewClient = object : WebViewClient() {
                override fun onPageFinished(view: WebView?, url: String?) {
                    super.onPageFinished(view, url)
                    if (!url.isNullOrBlank()) {
                        urlInput.setText(url)
                    }
                }
            }
        }

        root.addView(topBar, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT))
        root.addView(badge, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, LinearLayout.LayoutParams.WRAP_CONTENT))
        root.addView(browserWebView, LinearLayout.LayoutParams(LinearLayout.LayoutParams.MATCH_PARENT, 0, 1f))
        setContentView(root)

        if (proxyBridgeAddr.isNotBlank() && WebViewFeature.isFeatureSupported(WebViewFeature.PROXY_OVERRIDE)) {
            val proxyConfig = ProxyConfig.Builder()
                .addProxyRule("http://$proxyBridgeAddr")
                .addBypassRule("127.0.0.1")
                .addBypassRule("localhost")
                .build()
            ProxyController.getInstance().setProxyOverride(proxyConfig, { it.run() }) {
                proxyApplied = true
                runOnUiThread { navigateTo(startUrl) }
            }
        } else {
            navigateTo(startUrl)
        }
    }

    private fun makeNavBtn(label: String, onClick: () -> Unit): Button {
        return Button(this).apply {
            text = label
            setTextColor(Color.parseColor("#E6E4F0"))
            setBackgroundColor(Color.parseColor("#2A2933"))
            textSize = 14f
            minWidth = 0
            minimumWidth = 86
            minHeight = 0
            minimumHeight = 86
            setPadding(12, 4, 12, 4)
            setOnClickListener { onClick() }
        }
    }

    private fun navigateTo(raw: String) {
        val trimmed = raw.trim()
        if (trimmed.isEmpty()) return
        val target = if (trimmed.startsWith("http://") || trimmed.startsWith("https://")) {
            trimmed
        } else {
            "https://$trimmed"
        }
        browserWebView.loadUrl(target)
    }

    override fun onDestroy() {
        if (proxyApplied && WebViewFeature.isFeatureSupported(WebViewFeature.PROXY_OVERRIDE)) {
            try {
                ProxyController.getInstance().clearProxyOverride({ it.run() }) {}
            } catch (_: Exception) {
            }
        }
        val pid = profileId
        thread {
            try {
                val enc = URLEncoder.encode(pid, "UTF-8")
                val conn = URL("http://127.0.0.1:17980/api/v1/profiles/$enc/stop").openConnection() as HttpURLConnection
                conn.requestMethod = "POST"
                conn.connectTimeout = 500
                conn.readTimeout = 500
                conn.responseCode
            } catch (_: Exception) {
            }
        }
        super.onDestroy()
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
