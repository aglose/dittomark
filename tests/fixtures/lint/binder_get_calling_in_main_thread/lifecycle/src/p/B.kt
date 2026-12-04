package p

import android.app.Activity
import android.app.ListActivity
import android.app.Service
import android.content.Intent
import android.os.Binder
import android.os.Binder.getCallingPid
import android.os.Bundle
import android.os.IBinder
import androidx.fragment.app.Fragment

class A : Activity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        Binder.getCallingUid()
        android.os.Binder.getCallingPid()
        getCallingPid()
        Runnable { Binder.getCallingUid() }.run()
        fun local() { Binder.getCallingUid() }
        object : Runnable { override fun run() { Binder.getCallingUid() } }.run()
        class L { val x = Binder.getCallingUid(); init { Binder.getCallingPid() } }
    }
    override fun onResume() { super.onResume(); Binder.getCallingUid() }
    override fun onStart() { super.onStart(); Binder.getCallingUid() }
    override fun onRestart() { super.onRestart(); Binder.getCallingUid() }
    fun onCreate() { Binder.getCallingUid() }
    val p = Binder.getCallingUid()
    companion object { fun onCreate() { Binder.getCallingUid() } }
}

class LA : ListActivity() {
    override fun onCreate(savedInstanceState: Bundle?) { Binder.getCallingUid() }
}

open class Base : Activity()
class Sub : Base() {
    override fun onStart() { super.onStart(); Binder.getCallingPid() }
}

class S : Service() {
    override fun onBind(intent: Intent?): IBinder? { Binder.getCallingUid(); return null }
    override fun onCreate() { Binder.getCallingUid() }
    override fun onRebind(intent: Intent?) { Binder.getCallingUid() }
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int { Binder.getCallingUid(); return 0 }
}

class F : Fragment() {
    override fun onStart() { Binder.getCallingUid() }
}

@Suppress("DEPRECATION")
class OF : android.app.Fragment() {
    override fun onViewCreated(view: android.view.View, savedInstanceState: Bundle?) { Binder.getCallingUid() }
}

class Plain {
    fun onCreate() { Binder.getCallingUid() }
}

class MyBinder : Binder() {
    fun x() = getCallingUid()
}
