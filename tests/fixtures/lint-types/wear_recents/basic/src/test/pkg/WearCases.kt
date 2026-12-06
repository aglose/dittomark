package test.pkg

import android.annotation.SuppressLint
import android.content.Intent
import android.content.Intent.FLAG_ACTIVITY_CLEAR_TOP
import android.content.Intent.FLAG_ACTIVITY_NEW_TASK as NEW_TASK_ALIAS

object CustomFlags {
    const val FLAG_ACTIVITY_NEW_TASK = 1
    val FLAG_ACTIVITY_CLEAR_TOP: Int get() = 2
}

fun FLAG_ACTIVITY_NEW_TASK(): Int = 0
fun takeNamed(FLAG_ACTIVITY_NEW_TASK: Int) {}

class WearCases {
    fun testFlags(intent: Intent) {
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        intent.addFlags(FLAG_ACTIVITY_CLEAR_TOP)
        intent.addFlags(NEW_TASK_ALIAS)
        val a = CustomFlags.FLAG_ACTIVITY_NEW_TASK
        val b = CustomFlags.FLAG_ACTIVITY_CLEAR_TOP
        val c = FLAG_ACTIVITY_NEW_TASK()
        takeNamed(FLAG_ACTIVITY_NEW_TASK = 1)
        val FLAG_ACTIVITY_NEW_TASK = 42
        val y = FLAG_ACTIVITY_NEW_TASK
        val z = intent.flags and Intent.FLAG_ACTIVITY_CLEAR_TOP
    }

    @SuppressLint("WearRecents")
    fun suppressed(intent: Intent) {
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }

    @Suppress("WearRecents")
    fun suppressedKt(intent: Intent) {
        intent.addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
    }
}
