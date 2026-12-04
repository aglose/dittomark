package com.example

import android.content.Context
import android.content.Context.MODE_WORLD_READABLE
import android.content.Context.MODE_WORLD_WRITEABLE as WW
import java.io.File

annotation class Mode(val v: Int)

class Files(val context: Context) {
    fun a() {
        context.openFileOutput("a", Context.MODE_WORLD_READABLE)
        context.openFileOutput("b", Context.MODE_WORLD_WRITEABLE)
        context.getSharedPreferences("c", MODE_WORLD_READABLE)
        context.getDir("d", android.content.Context.MODE_WORLD_WRITEABLE)
        val mode = Context.MODE_PRIVATE or Context.MODE_WORLD_READABLE
        val ww = WW
        val s = "$MODE_WORLD_READABLE ${Context.MODE_WORLD_WRITEABLE}"
        val r = ::MODE_WORLD_READABLE
        val q = Context::MODE_WORLD_WRITEABLE
        other(MODE_WORLD_READABLE = 1)
        MODE_WORLD_WRITEABLE()
        this.MODE_WORLD_WRITEABLE
        val b = `MODE_WORLD_READABLE`
        val safe = Context.MODE_PRIVATE
        val lower = Context.mode_world_readable
        context?.MODE_WORLD_READABLE
        Context.MODE_WORLD_READABLE.toString()
        Context.MODE_WORLD_READABLE.inv()
        (MODE_WORLD_READABLE)
        MODE_WORLD_READABLE++
        MODE_WORLD_WRITEABLE = 3
        MODE_WORLD_WRITEABLE += 3
        MODE_WORLD_READABLE[0]
        MODE_WORLD_READABLE!!
        MODE_WORLD_READABLE as Int
        MODE_WORLD_READABLE is Int
        if (MODE_WORLD_READABLE in 0..2) return
        MODE_WORLD_WRITEABLE { }
        MODE_WORLD_READABLE.MODE_WORLD_WRITEABLE()
        MODE_WORLD_READABLE.x
        x.MODE_WORLD_READABLE.y
        MODE_WORLD_READABLE@ for (i in 0..1) break@MODE_WORLD_READABLE
    }

    fun other(MODE_WORLD_READABLE: Int) {}

    var MODE_WORLD_WRITEABLE = 2

    fun MODE_WORLD_WRITEABLE() {}

    fun MODE_WORLD_WRITEABLE(block: () -> Unit) {}

    @Suppress("MODE_WORLD_READABLE")
    fun x(f: File) {
        f.setReadable(true, false)
        f.setWritable(true, false)
    }

    @Mode(Context.MODE_WORLD_READABLE)
    fun annotated(@Mode(MODE_WORLD_READABLE) p: Int = MODE_WORLD_READABLE) {}

    @android.annotation.SuppressLint("WorldReadableFiles")
    fun suppressed() {
        context.openFileOutput("a", Context.MODE_WORLD_READABLE)
        context.openFileOutput("b", Context.MODE_WORLD_WRITEABLE)
    }
}

typealias Alias = MODE_WORLD_READABLE

val typed: MODE_WORLD_READABLE? = null

val list: List<MODE_WORLD_READABLE> = listOf<MODE_WORLD_READABLE>()

val classRef = MODE_WORLD_READABLE::class

enum class E {
    MODE_WORLD_WRITEABLE;

    fun f() = MODE_WORLD_WRITEABLE
}
