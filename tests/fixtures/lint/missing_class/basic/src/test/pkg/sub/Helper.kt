package test.pkg.sub

import android.app.Service
import android.content.Intent
import android.os.IBinder

class Helper : Service() {
    override fun onBind(intent: Intent?): IBinder? = null
}
