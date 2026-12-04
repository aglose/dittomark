package app.pkg

import android.content.Context
import com.firebase.jobdispatcher.FirebaseJobDispatcher
import com.firebase.jobdispatcher.FirebaseJobDispatcher as Fjd
import com.google.android.gms.gcm.GcmNetworkManager
import com.google.android.gms.gcm.GcmNetworkManager as Gnm
import com.google.android.gms.gcm.GcmNetworkManager.getInstance as gi

fun calls(c: Context) {
    val a = Fjd(c)
    val b = Gnm.getInstance(c)
    val d = gi(c)
    val e = `FirebaseJobDispatcher`(c)
    val g = GcmNetworkManager.`getInstance`(c)
    val h = `GcmNetworkManager`.getInstance(c)
    val i = com.google.android.gms.gcm.GcmNetworkManager
        .getInstance(c)
    val j = GcmNetworkManager.getInstance(c)?.hashCode()
    val k = listOf(1).map { FirebaseJobDispatcher(it) }
    val l = "${GcmNetworkManager.getInstance(c)}"
}

class Defaults(val d: Any = FirebaseJobDispatcher(1), val e: Any = GcmNetworkManager.getInstance(null)) {
    init {
        FirebaseJobDispatcher(2)
    }
}

class Plain(d: Any = FirebaseJobDispatcher(3)) {
    val x = FirebaseJobDispatcher(4)
}

class Sub : FirebaseJobDispatcher {
    constructor(d: Any) : super(d)
}

class Sub2(x: Int = 0) : FirebaseJobDispatcher(x)

val anon = object : FirebaseJobDispatcher(FirebaseJobDispatcher(5)) {}

class Shadow {
    class FirebaseJobDispatcher(val x: Int)
    fun f() = FirebaseJobDispatcher(6)
}

fun local(): Any {
    class GcmNetworkManager { companion object { fun getInstance(c: Any?) = 1 } }
    return GcmNetworkManager.getInstance(null)
}
