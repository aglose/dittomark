package p

import android.os.Binder as B
import android.os.Binder.getCallingUid as uid
import android.os.Bundle
import androidx.appcompat.app.AppCompatActivity

class Compat : AppCompatActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        B.getCallingUid()
        uid()
        (B).getCallingPid()
        val f = fun() { B.getCallingPid() }
        thread(B.getCallingUid())
    }
    fun onStart(x: Int = B.getCallingUid()) {}
    internal fun onRestart(y: Int) { B.getCallingUid() }
    @JvmName("onRestart") fun other() { B.getCallingUid() }
    val v: Int get() = B.getCallingUid()
    fun thread(x: Int) {}
}

class Holder {
    val activity = object : AppCompatActivity() {
        override fun onStart() { B.getCallingPid() }
    }
}

fun topLevel() = B.getCallingUid()
fun onCreate() = B.getCallingUid()
