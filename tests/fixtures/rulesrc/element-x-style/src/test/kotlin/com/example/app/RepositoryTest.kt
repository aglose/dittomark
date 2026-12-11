package com.example.app

import android.util.Log

class RepositoryTest {
    fun testLoad() {
        Log.i("tag", "in a test")
        val r = runCatching { Repository().load() }
        Thread.sleep(1)
    }
}
