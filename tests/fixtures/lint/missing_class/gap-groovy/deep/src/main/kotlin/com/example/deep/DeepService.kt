package com.example.deep

import android.app.Service
import android.content.Intent
import android.os.IBinder

class DeepService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}
