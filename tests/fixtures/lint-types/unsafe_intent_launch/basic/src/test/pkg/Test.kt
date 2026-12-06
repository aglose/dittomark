package test.pkg

import android.annotation.SuppressLint
import android.app.Activity
import android.app.PendingIntent
import android.app.Service
import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.content.IntentFilter
import android.os.Bundle
import android.os.IBinder

class ExportedActivity : Activity() {
    override fun onNewIntent(intent: Intent) {
        super.onNewIntent(intent)
        startActivity(intent)
    }

    override fun onActivityResult(requestCode: Int, resultCode: Int, data: Intent?) {
        super.onActivityResult(requestCode, resultCode, data)
        if (data != null) {
            startActivityForResult(data, 1)
        }
    }

    fun testUnparcel(bundle: Bundle) {
        val nested1: Intent? = intent.getParcelableExtra("nested")
        if (nested1 != null) {
            startActivity(nested1)
        }
        val nested2: Intent? = getIntent().getParcelableExtra("nested2")
        if (nested2 != null) {
            startActivity(nested2)
        }
        val fromProp = intent
        startActivity(fromProp)

        val fromGetter = getIntent()
        startActivity(fromGetter)

        val fromBundle: Intent? = bundle.getParcelable("b")
        if (fromBundle != null) {
            startActivity(fromBundle)
        }

        val uri = Intent.parseUri(intent.getStringExtra("u"), 0)
        startActivity(uri)

        val uriSafe = Intent.parseUri("https://example.com", 0)
        startActivity(uriSafe)

        val cloned = intent.cloneFilter()
        startActivity(cloned)

        val viaHelper = identityIntent(getIntent())
        startActivity(viaHelper)

        launchHelper(getIntent())
    }

    private fun identityIntent(i: Intent): Intent = i

    private fun launchHelper(i: Intent) {
        startActivity(i)
    }

    fun testScopeAndPending(i: Intent) {
        getIntent().putExtra("a", 1).let {
            startActivity(it)
        }
        PendingIntent.getActivity(this, 0, getIntent(), PendingIntent.FLAG_IMMUTABLE)
    }

    @SuppressLint("UnsafeIntentLaunch")
    fun suppressed(bundle: Bundle) {
        val x: Intent? = bundle.getParcelable("k")
        if (x != null) startActivity(x)
    }
}

class ImplicitExportedActivity : Activity() {
    override fun onNewIntent(intent: Intent) {
        startActivity(intent)
    }
}

class NonExportedActivity : Activity() {
    override fun onNewIntent(intent: Intent) {
        startActivity(intent)
    }

    fun testGetIntent() {
        startActivity(getIntent())
    }
}

class ProtectedActivity : Activity() {
    override fun onNewIntent(intent: Intent) {
        startActivity(intent)
    }
}

class NormalPermActivity : Activity() {
    override fun onNewIntent(intent: Intent) {
        startActivity(intent)
    }
}

class ExportedService : Service() {
    override fun onBind(intent: Intent): IBinder? {
        startService(intent)
        return null
    }

    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent != null) {
            startActivity(intent)
        }
        return START_NOT_STICKY
    }
}

class NonExportedService : Service() {
    override fun onBind(intent: Intent): IBinder? = null
    override fun onStartCommand(intent: Intent?, flags: Int, startId: Int): Int {
        if (intent != null) startActivity(intent)
        return START_NOT_STICKY
    }
}

class ExportedReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action == Intent.ACTION_BOOT_COMPLETED) {
            context.startActivity(intent)
            return
        }
        when (intent.action) {
            Intent.ACTION_BATTERY_LOW -> context.startActivity(intent)
            else -> context.startActivity(intent)
        }
    }
}

class NonExportedReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        context.startActivity(intent)
    }
}

class DynamicUnprotectedReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        context.startActivity(intent)
    }
}

class DynamicProtectedReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        context.startActivity(intent)
    }
}

fun registerDynamicReceivers(ctx: Context) {
    ctx.registerReceiver(DynamicUnprotectedReceiver(), IntentFilter("test.pkg.CUSTOM"))
    ctx.registerReceiver(DynamicProtectedReceiver(), IntentFilter("test.pkg.CUSTOM"), Context.RECEIVER_NOT_EXPORTED)
    val anon = object : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
            context.startActivity(intent)
        }
    }
    ctx.registerReceiver(anon, IntentFilter("test.pkg.ANON"))
}
