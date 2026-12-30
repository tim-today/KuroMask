package com.kuromask.app

object NativeBridge {
    init {
        System.loadLibrary("kuromask")
    }

    external fun startControlPlane(dataDir: String, listenAddr: String): Boolean
}
