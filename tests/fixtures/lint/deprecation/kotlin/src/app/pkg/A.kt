package app.pkg

import android.content.Context
import android.service.chooser.ChooserTargetService
import com.firebase.jobdispatcher.FirebaseJobDispatcher
import com.google.android.gms.gcm.GcmNetworkManager
import androidx.wear.watchface.WatchFaceService

fun f(c: Context) {
    val d = FirebaseJobDispatcher(c)
    val e = com.firebase.jobdispatcher.FirebaseJobDispatcher(c)
    val g = GcmNetworkManager.getInstance(c)
    val h = com.google.android.gms.gcm.GcmNetworkManager.getInstance(c)
    val i = GcmNetworkManager.other()
}

abstract class Chooser : ChooserTargetService()
abstract class Chooser2 : Chooser()
abstract class Watch : WatchFaceService()
abstract class Watch2 : android.support.wearable.watchface.WatchFaceService()
abstract class Watch3 : Watch()
class Disp : FirebaseJobDispatcher(1)
val anon = object : WatchFaceService() {}
