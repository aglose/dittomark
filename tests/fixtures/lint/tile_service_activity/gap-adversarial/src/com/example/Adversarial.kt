package com.example

import android.app.PendingIntent
import android.content.Intent
import android.service.quicksettings.TileService

val shared = Intent("top")

fun makeTop(): Intent = Intent("t")

class Holder {
    lateinit var shared: PendingIntent
    lateinit var launch: PendingIntent
}

open class PendingBase : TileService() {
    lateinit var shared: PendingIntent
}

// `shared` is the inherited PendingIntent, not the top-level Intent.
class Inherits : PendingBase() {
    fun go() {
        startActivityAndCollapse(shared)
    }
}

class ThisShadow : TileService() {
    lateinit var member: PendingIntent
    private val launch = Intent("l")

    fun dotThis() {
        val member = Intent("local")
        startActivityAndCollapse(this.member)
        startActivityAndCollapse(member)
    }

    fun receiver(h: Holder) {
        with(h) { startActivityAndCollapse(launch) }
        h.apply { startActivityAndCollapse(shared) }
        run { startActivityAndCollapse(launch) }
    }

    fun whenSubject(p: PendingIntent) {
        val i = Intent("x")
        when (val i = p) {
            else -> startActivityAndCollapse(i)
        }
    }

    fun forDestructuring(pairs: List<Pair<PendingIntent, Int>>) {
        val i = Intent("x")
        for ((i, n) in pairs) {
            startActivityAndCollapse(i)
        }
        pairs.forEach { (i, n) -> startActivityAndCollapse(i) }
    }

    fun localFun(p: PendingIntent) {
        fun makeTop(): PendingIntent = p
        startActivityAndCollapse(makeTop())
    }

    fun topLevel() {
        startActivityAndCollapse(shared)
        startActivityAndCollapse(makeTop())
    }

    class Nested {
        fun startActivityAndCollapse(i: Intent) {}
        fun go(i: Intent) {
            startActivityAndCollapse(i)
        }
    }

    inner class Inner {
        fun go(i: Intent) {
            startActivityAndCollapse(i)
        }
    }

    fun anon(i: Intent) {
        val r = object : Runnable {
            override fun run() {
                startActivityAndCollapse(i)
            }
        }
        val s = object {
            fun startActivityAndCollapse(x: Intent) {}
            fun go() = startActivityAndCollapse(i)
        }
    }

    companion object {
        lateinit var compShared: PendingIntent
    }
}

val compShared = Intent("c")

class UsesCompanion : TileService() {
    fun go() {
        startActivityAndCollapse(compShared)
    }
    companion object {
        lateinit var compShared: PendingIntent
    }
}

fun TileService.ext(i: Intent) {
    startActivityAndCollapse(i)
}
