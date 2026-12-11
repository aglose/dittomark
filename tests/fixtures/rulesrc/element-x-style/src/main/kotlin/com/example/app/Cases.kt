package com.example.app

import android.util.Log
import android.util.Printer
import java.util.concurrent.TimeUnit

val Context.settings by preferencesDataStore(name = "settings")
val Context.other by lazy { 1 }

class Repository {
    fun load(): Result<Int> = runCatching { 42 }

    fun testSomething() {
        Thread.sleep(10)
        Log.d("tag", "message")
    }

    fun testAnotherOne(): Int = runCatching { 1 }.getOrDefault(0)

    fun fine(): Int {
        TimeUnit.SECONDS.sleep(1)
        return 1
    }

    /** Documented; its name is longer than the rule's limit. */
    fun testWithAnExtremelyLongNameThatIsNotReportedByTheRule() = Unit
}

class Context

fun preferencesDataStore(name: String): Int = name.length
