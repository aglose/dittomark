package com.example.other

import android.content.Context

class Probe(val context: Context) {
    fun a(x: Any) {
        val c1 = MODE_WORLD_READABLE()
        val c2 = MODE_WORLD_WRITEABLE(1, 2)
        val r1 = MODE_WORLD_READABLE::foo
        val r2 = Context.MODE_WORLD_READABLE::foo
        val q1 = Context.MODE_WORLD_READABLE()
        val q2 = x.MODE_WORLD_WRITEABLE()
        val g = MODE_WORLD_READABLE<Int>()
        when (MODE_WORLD_READABLE) {
            MODE_WORLD_WRITEABLE -> {}
            else -> {}
        }
        val l = { MODE_WORLD_READABLE }
        val o = object : MODE_WORLD_WRITEABLE() {}
        val o2 = object : MODE_WORLD_WRITEABLE {}
        val t = x as MODE_WORLD_READABLE
        val u = MODE_WORLD_READABLE.Companion
        val v = MODE_WORLD_READABLE.Nested()
        throw MODE_WORLD_READABLE
    }

    val d by MODE_WORLD_READABLE

    @MODE_WORLD_READABLE
    fun annotated() {}

    @MODE_WORLD_WRITEABLE(1)
    fun annotated2() {}
}

class Unresolved : MODE_WORLD_READABLE()

class Unresolved2 : MODE_WORLD_READABLE

class Unresolved3 : MODE_WORLD_READABLE by MODE_WORLD_WRITEABLE

fun MODE_WORLD_READABLE.ext() = this

fun top(p: Int = MODE_WORLD_WRITEABLE): Int = MODE_WORLD_WRITEABLE
