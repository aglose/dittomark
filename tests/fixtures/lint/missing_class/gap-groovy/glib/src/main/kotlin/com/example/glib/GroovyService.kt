package com.example.glib

import android.app.Service
import android.content.Intent
import android.os.IBinder

class GroovyService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}
