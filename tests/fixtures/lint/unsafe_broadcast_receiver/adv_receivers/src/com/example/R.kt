package com.example

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent as Intnt
import android.content.Intent
import android.util.Log

class Outer {
    class Inner : BroadcastReceiver() {
        override fun onReceive(context: Context?, intent: Intent?) {
            Log.d("x", "y")
        }
    }
}

class Six : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val i: Intent = intent
        Log.d("x", "$i")
    }
}

open class Base : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        Log.d("x", "y")
    }
}

class Seven : Base()

class Eight : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intnt) {
        Log.d("x", "y")
    }
    fun onReceive(context: Context, intent: Intent, extra: Int) {
        Log.d("x", "y")
    }
}
