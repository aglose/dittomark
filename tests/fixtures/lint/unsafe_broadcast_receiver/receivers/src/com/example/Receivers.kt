package com.example

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

class NoCheck : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Log.d("x", "received")
    }
}

class UsesIntent : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        handle(intent)
    }

    private fun handle(intent: Intent) {
        if (intent.getAction() == Intent.ACTION_BOOT_COMPLETED) Log.d("x", "boot")
    }
}

class PropertyAccess : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.action != Intent.ACTION_BOOT_COMPLETED) return
        Log.d("x", "boot")
    }
}

class CallsGetAction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent.getAction() != Intent.ACTION_BOOT_COMPLETED) return
        Log.d("x", "boot")
    }
}

class SafeCallGetAction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent?) {
        if (intent?.getAction() != Intent.ACTION_BOOT_COMPLETED) return
        Log.d("x", "boot")
    }
}

class ExpressionBody : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = Unit
}

class OtherIntent : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val other = Intent("x")
        if (other.getAction() != Intent.ACTION_BOOT_COMPLETED) return
    }
}

class InLambda : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val check = { i: Intent -> i.getAction() == Intent.ACTION_BOOT_COMPLETED }
        Log.d("x", "boot $check")
    }
}

class Outer {
    class Nested : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
        }
    }
}

class Bare : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}

class SecondAction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}

class SecondFilter : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}

class Custom : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}

class NoFilter : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}

class NullableIntent : BroadcastReceiver() {
    override fun onReceive(context: Context?, intent: Intent?) {
        Log.d("x", "got $intent")
    }
}

class OtherNames : BroadcastReceiver() {
    override fun onReceive(c: Context, i: Intent) {
        val intent = 1
        Log.d("x", "got $intent")
    }
}

class Shadowed : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        listOf(1).forEach { intent -> Log.d("x", "got $intent") }
    }
}

class Overloads : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        onReceive(context)
    }

    fun onReceive(context: Context) {
    }

    fun onReceive(context: Context, intent: String) {
    }
}

abstract class Base : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}

class Indirect : Base()

object AnObject : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}

/** Not in the manifest. */
class Unregistered : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
    }
}
