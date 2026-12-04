package com.example.sub

import android.content.BroadcastReceiver
import android.content.Context
import android.content.Intent

class Qualified : BroadcastReceiver() {
    override fun onReceive(context: Context, intent: Intent) {
        val action = intent.action
        println(action)
    }
}
