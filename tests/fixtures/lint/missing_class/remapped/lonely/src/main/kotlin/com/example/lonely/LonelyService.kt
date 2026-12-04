package com.example.lonely

import android.app.Service
import android.content.Intent
import android.os.IBinder

class LonelyService : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}
