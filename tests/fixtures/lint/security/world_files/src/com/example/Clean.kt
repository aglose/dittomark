package com.example

import android.content.Context

class Clean(val context: Context) {
    fun a() {
        context.openFileOutput("a", Context.MODE_PRIVATE)
        context.getSharedPreferences("c", Context.MODE_APPEND)
        // Context.MODE_WORLD_READABLE in a comment
        val text = "MODE_WORLD_WRITEABLE in a string"
    }
}
