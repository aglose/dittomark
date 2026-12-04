package test.pkg

import android.os.Build
import android.os.Build.VERSION
import android.os.Build.VERSION.SDK_INT
import android.os.Build.VERSION_CODES

const val MY_LEVEL = 21
const val NEWER = 30

class Checks {
    fun operators() {
        if (Build.VERSION.SDK_INT >= 21) println()
        if (Build.VERSION.SDK_INT >= 24) println()
        if (Build.VERSION.SDK_INT >= 25) println()
        if (Build.VERSION.SDK_INT > 23) println()
        if (Build.VERSION.SDK_INT > 24) println()
        if (Build.VERSION.SDK_INT < 23) println()
        if (Build.VERSION.SDK_INT < 25) println()
        if (Build.VERSION.SDK_INT <= 23) println()
        if (Build.VERSION.SDK_INT == 21) println()
        if (Build.VERSION.SDK_INT == 30) println()
        if (Build.VERSION.SDK_INT != 21) println()
        if (Build.VERSION.SDK_INT != 30) println()
        if (21 <= Build.VERSION.SDK_INT) println()
        if (30 < Build.VERSION.SDK_INT) println()
        if (21 > Build.VERSION.SDK_INT) println()
    }

    fun spellings() {
        if (VERSION.SDK_INT >= VERSION_CODES.LOLLIPOP) println()
        if (SDK_INT >= Build.VERSION_CODES.N) println()
        if (SDK_INT >= Build.VERSION_CODES.O) println()
        if (android.os.Build.VERSION.SDK_INT >= 19) println()
        if (SDK_INT >= MY_LEVEL) println()
        if (SDK_INT >= NEWER) println()
        if (SDK_INT > 0) println()
        if (SDK_INT >= 21L) println()
        val ok = SDK_INT >= 23
        val sum = SDK_INT + 1 >= 21
        println(ok && sum)
    }

    fun ranges() {
        if (SDK_INT in 21..30) println()
        if (SDK_INT in 1 until 24) println()
        if (SDK_INT in 1..23) println()
        if (SDK_INT !in 1..23) println()
    }

    fun nested(flag: Boolean) {
        if (SDK_INT >= 28) {
            if (SDK_INT >= 26) println()
            if (SDK_INT >= 29) println()
        } else {
            if (SDK_INT >= 28) println()
            if (SDK_INT < 30) println()
        }
        if (SDK_INT < 26) {
            if (SDK_INT >= 26) println()
            if (SDK_INT >= 25) println()
        }
        if (flag && SDK_INT >= 21) println()
        if (SDK_INT >= 21 && flag) println()
        if (SDK_INT >= 29 && SDK_INT >= 28) println()
        if (SDK_INT < 29 || SDK_INT >= 28) println()
        if (SDK_INT >= 30 && flag) {
        } else {
            if (SDK_INT >= 30) println()
        }
    }

    fun whens(x: Int) {
        when {
            SDK_INT >= 30 -> println()
            SDK_INT >= 28 -> if (SDK_INT >= 29) println()
            SDK_INT >= 21 -> println()
            else -> println()
        }
        when (SDK_INT) {
            in 26..29 -> if (SDK_INT >= 27) println()
            30 -> if (SDK_INT == 30) println()
            else -> println()
        }
        when (x) {
            1 -> if (SDK_INT >= 23) println()
            else -> println()
        }
    }

    fun lambdas(items: List<String>) {
        items.forEach { if (SDK_INT >= 23) println(it) }
        val list = buildList { if (SDK_INT >= 26) add(1) }
        println(list)
        val runnable = object : Runnable {
            override fun run() {
                if (SDK_INT >= 22) println()
            }
        }
        runnable.run()
    }
}

val top = if (Build.VERSION.SDK_INT >= 22) 1 else 2
