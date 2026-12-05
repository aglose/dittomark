package test.pkg

import android.content.BroadcastReceiver
import android.content.Context
import android.content.IntentFilter

fun testTarget33(ctx: Context, r: BroadcastReceiver) {
    ctx.registerReceiver(r, IntentFilter("com.example.CUSTOM"))
}
