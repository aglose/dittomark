package com.example

import android.app.PendingIntent
import android.content.Intent
import android.service.quicksettings.TileService

class MyTile : TileService() {
    private val stored = Intent("a")
    private val typed: Intent = make()
    private val pendingStored = PendingIntent.getActivity(this, 0, stored, PendingIntent.FLAG_IMMUTABLE)

    fun make(): Intent = Intent("m")

    fun makePending(i: Intent): PendingIntent = PendingIntent.getActivity(this, 0, i, PendingIntent.FLAG_IMMUTABLE)

    fun direct() {
        startActivityAndCollapse(Intent("x"))
        startActivityAndCollapse(android.content.Intent("x"))
    }

    fun local() {
        val intent = Intent("x").addFlags(Intent.FLAG_ACTIVITY_NEW_TASK)
        @Suppress("DEPRECATION")
        startActivityAndCollapse(intent)
    }

    fun pending(i: Intent) {
        startActivityAndCollapse(PendingIntent.getActivity(this, 0, i, PendingIntent.FLAG_IMMUTABLE))
        val p = PendingIntent.getActivity(this, 0, i, PendingIntent.FLAG_IMMUTABLE)
        startActivityAndCollapse(p)
        startActivityAndCollapse(pendingStored)
        startActivityAndCollapse(makePending(i))
        val typedPending: PendingIntent = p
        startActivityAndCollapse(typedPending)
    }

    fun param(i: Intent, nullable: Intent?) {
        startActivityAndCollapse(i)
        this.startActivityAndCollapse(i)
        startActivityAndCollapse(stored)
        startActivityAndCollapse(typed)
        startActivityAndCollapse(make())
        startActivityAndCollapse(Intent("x").apply { addFlags(1) })
        startActivityAndCollapse((i))
        startActivityAndCollapse(nullable ?: return)
        startActivityAndCollapse(nullable!!)
        startActivityAndCollapse(
            Intent("x")
                .setPackage("p")
                .putExtra("k", 1),
        )
    }

    fun shadow(i: PendingIntent) {
        val stored = i
        startActivityAndCollapse(stored)
    }

    inner class Helper {
        fun go(i: Intent) {
            startActivityAndCollapse(i)
        }
    }
}

open class BaseTile : TileService()

class DerivedTile : BaseTile() {
    fun go(i: Intent) {
        startActivityAndCollapse(i)
    }
}

class NotATile {
    fun startActivityAndCollapse(i: Intent) {}
    fun go(i: Intent) {
        startActivityAndCollapse(i)
    }
}

fun outside(t: TileService, d: DerivedTile, n: NotATile, i: Intent) {
    t.startActivityAndCollapse(i)
    d.startActivityAndCollapse(i)
    n.startActivityAndCollapse(i)
}
