package com.example

import android.content.*

class StarImport : BroadcastReceiver() {
    override fun onReceive(c: Context?, i: Intent?) {
        println(i)
    }
}

/** Not the same Intent. */
class Intent2
