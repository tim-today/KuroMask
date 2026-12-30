package com.kuromask.app

import android.content.Intent
import android.net.VpnService
import android.os.ParcelFileDescriptor

class KuroMaskVpnService : VpnService() {

    private var vpnInterface: ParcelFileDescriptor? = null

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent?.action == ACTION_STOP) {
            stopVpn()
            stopSelf()
            return START_NOT_STICKY
        }
        startVpn()
        return START_STICKY
    }

    private fun startVpn() {
        if (vpnInterface != null) return
        val builder = Builder()
            .setSession("KuroMask Zero-MITM VPN")
            .addAddress("10.233.233.1", 32)
            .addRoute("0.0.0.0", 0)
            .addDisallowedApplication(packageName)
        vpnInterface = builder.establish()
    }

    private fun stopVpn() {
        try {
            vpnInterface?.close()
        } catch (_: Exception) {
        } finally {
            vpnInterface = null
        }
    }

    override fun onDestroy() {
        stopVpn()
        super.onDestroy()
    }

    companion object {
        const val ACTION_STOP = "com.kuromask.app.STOP_VPN"
    }
}
