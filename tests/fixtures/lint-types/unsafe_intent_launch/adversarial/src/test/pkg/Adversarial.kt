package test.pkg

import android.app.Activity
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.IBinder

class AdversarialActivity : Activity() {
    override fun onNewIntent(intent: Intent) {
        // Negative: reassigned to fresh Intent before launch.
        var local = intent
        local = Intent()
        startActivity(local)

        // Negative: wrapping Intent in non-launch constructor.
        val wrapper = Intent(intent)
        val ignored = wrapper
    }

    fun testChainAndSetResult() {
        // Positive: synthetic `intent` modified by `putExtra` (returns self).
        startActivity(intent.putExtra("k", 1))

        // Positive: depth == 3 interprocedural call.
        depth1(getIntent())

        // Positive in lint (resolveCallDepth 0..=3 enters 4 calls), Negative at 5 calls (`tooDeep5`).
        tooDeep1(getIntent())
        beyondMax1(getIntent())
    }

    override fun onActivityReenter(resultCode: Int, data: Intent) {
        setResult(RESULT_OK, data)
    }

    private fun depth1(i: Intent) { depth2(i) }
    private fun depth2(i: Intent) { depth3(i) }
    private fun depth3(i: Intent) { startActivity(i) }

    private fun tooDeep1(i: Intent) { tooDeep2(i) }
    private fun tooDeep2(i: Intent) { tooDeep3(i) }
    private fun tooDeep3(i: Intent) { tooDeep4(i) }
    private fun tooDeep4(i: Intent) { startActivity(i) }

    private fun beyondMax1(i: Intent) { beyondMax2(i) }
    private fun beyondMax2(i: Intent) { beyondMax3(i) }
    private fun beyondMax3(i: Intent) { beyondMax4(i) }
    private fun beyondMax4(i: Intent) { beyondMax5(i) }
    private fun beyondMax5(i: Intent) { startActivity(i) }
}

class AdversarialService : Service() {
    override fun onBind(intent: Intent): IBinder? = null

    override fun onUnbind(intent: Intent): Boolean {
        startActivity(intent)
        return false
    }

    override fun onRebind(intent: Intent) {
        startActivity(intent)
    }

    override fun onTaskRemoved(rootIntent: Intent) {
        startActivity(rootIntent)
    }

    override fun onStart(intent: Intent?, startId: Int) {
        if (intent != null) {
            startActivity(intent)
        }
    }
}

class AdversarialReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        peekService(context, intent)
    }
}

fun testProtectedAnonReceivers(ctx: Context) {
    // Negative: protected by custom signature permission.
    val permAnon = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            context.startActivity(intent)
        }
    }
    ctx.registerReceiver(permAnon, IntentFilter("test.pkg.ACT"), "test.pkg.SIG_PERM", null)

    // Negative: protected system broadcast action.
    val sysAnon = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            context.startActivity(intent)
        }
    }
    ctx.registerReceiver(sysAnon, IntentFilter(Intent.ACTION_BOOT_COMPLETED))
}
