package test.pkg.other

import android.app.Service
import android.content.Intent

class OtherService : Service() {
    override fun onBind(intent: Intent?) = null
}
