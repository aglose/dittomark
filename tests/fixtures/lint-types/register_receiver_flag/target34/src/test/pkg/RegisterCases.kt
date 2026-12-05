package test.pkg

import android.app.Activity
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Handler

class FakeContext {
    fun registerReceiver(r: BroadcastReceiver?, f: IntentFilter) {}
}

class MyActivity : Activity() {
    fun testActivity(r: BroadcastReceiver, unknownFilter: IntentFilter, handler: Handler) {
        // Implicit this (Activity extends Context)
        registerReceiver(r, IntentFilter("com.example.CUSTOM"))
        registerReceiver(r, IntentFilter(Intent.ACTION_BATTERY_CHANGED))
        registerReceiver(r, unknownFilter)
        registerReceiver(null, IntentFilter("com.example.CUSTOM"))
        registerReceiver(r, IntentFilter("com.example.CUSTOM"), Context.RECEIVER_EXPORTED)
        registerReceiver(r, IntentFilter("com.example.CUSTOM"), Context.RECEIVER_NOT_EXPORTED)
        registerReceiver(r, IntentFilter("com.example.CUSTOM"), 0)
        registerReceiver(r, IntentFilter("com.example.CUSTOM"), "perm", handler)
        registerReceiver(r, IntentFilter("com.example.CUSTOM"), "perm", handler, Context.RECEIVER_NOT_EXPORTED)
        registerReceiver(r, IntentFilter("com.example.CUSTOM"), "perm", handler, 0)
    }
}

fun testExplicitContext(ctx: Context, fake: FakeContext, r: BroadcastReceiver) {
    ctx.registerReceiver(r, IntentFilter("com.example.CUSTOM"))
    ctx.registerReceiver(r, IntentFilter("com.example.CUSTOM"), Context.RECEIVER_EXPORTED)
    fake.registerReceiver(r, IntentFilter("com.example.CUSTOM"))
}
