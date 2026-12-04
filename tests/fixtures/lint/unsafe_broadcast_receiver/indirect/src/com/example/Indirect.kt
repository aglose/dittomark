package com.example

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

val Intent.getAction: String get() = "z"

/** An implicit receiver. */
class ApplyGetAction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        intent.apply { val a = getAction(); println(a) }
    }
}

class InTemplate : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Log.d("x", "got ${intent.getAction()}")
    }
}

class WithGetAction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        with(intent) { println(getAction()) }
    }
}

class RunAction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        intent.run { println(action) }
    }
}

/** The lambda's parameter is the intent. */
class LetIt : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        intent.let { println(it.action) }
    }
}

/** A local variable that is the intent. */
class Alias : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val i = intent; println(i.action)
    }
}

/** A reference to the getter is not a call of it. */
class CallableReference : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        println(intent::getAction)
    }
}

class Unrelated : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val n = android.app.Notification.Action.Builder(0, "t", null).build(); println(n.title)
    }
}

/** A property named getAction is not the getter. */
class ExtensionProperty : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        println(intent.getAction)
    }
}

class Wrapped : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        println((intent).action); println(intent!!.action)
    }
}

class SafeProperty : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        if (intent?.action == null) return
    }
}
