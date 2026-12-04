package com.example

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent
import android.util.Log

class WithReceiver : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        with(intent) {
            if (action == Intent.ACTION_TIMEZONE_CHANGED) Log.d("x", "tz")
        }
    }
}

class LocalAction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = "tz"
        Log.d("x", action)
    }
}

class LocalActionFromIntent : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.getStringExtra("action")
        Log.d("x", "got $action")
    }
}

class QualifiedTypes : BroadcastReceiver() {
    override fun onReceive(context: android.content.Context?, intent: android.content.Intent?) {
        Log.d("x", "tz")
    }
}

class ExtraOnly : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Log.d("x", intent.getStringExtra("time-zone") ?: "")
    }
}

class ExpressionChecks : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) = handle(intent.action)

    private fun handle(action: String?) {
        Log.d("x", "got $action")
    }
}

class ApplyBlock : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        intent.apply {
            Log.d("x", "got ${getAction()}")
        }
    }
}

class NestedFunction : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        fun log(intent: String) {
            Log.d("x", intent)
        }
        log("tz")
    }
}

class LoopVariable : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        for (intent in listOf("a", "b")) {
            Log.d("x", intent)
        }
    }
}

class CatchParameter : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        try {
            Log.d("x", "tz")
        } catch (intent: Exception) {
            Log.d("x", "failed", intent)
        }
    }
}

class LaterLocal : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Log.d("x", "got $intent")
        run {
            val intent = "later"
            Log.d("x", intent)
        }
    }
}

class EarlierLocal : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        run {
            val intent = "earlier"
            Log.d("x", intent)
            Log.d("x", "got $intent")
        }
    }
}

class Outer {
    class Dotted : BroadcastReceiver() {
        override fun onReceive(context: Context, intent: Intent) {
        }
    }
}

class Holder {
    companion object {
        class InCompanion : BroadcastReceiver() {
            override fun onReceive(context: Context, intent: Intent) {
            }
        }
    }
}

class ActionInTemplate : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = 1
        Log.d("x", "got $action")
    }
}

class NamedArgument : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        send(intent = "x")
    }

    private fun send(intent: String) {
        Log.d("x", intent)
    }
}

class ThisQualified : BroadcastReceiver() {
    val intent = "mine"

    override fun onReceive(context: Context, intent: Intent) {
        Log.d("x", this.intent)
    }
}
