@file:Mode(Context.MODE_WORLD_READABLE)

package com.example

import android.content.Context
import android.content.Context.MODE_WORLD_READABLE

annotation class Mode(val v: Int)

/** Uses [MODE_WORLD_READABLE] and [Context.MODE_WORLD_WRITEABLE]. */
open class Base(val m: Int)

class Holder(val c: Context) : Base(Context.MODE_WORLD_READABLE) {
    constructor(c: Context, x: Int) : this(c) { println(MODE_WORLD_READABLE + x) }

    init {
        val a = MODE_WORLD_READABLE
    }

    val prop get() = Context.MODE_WORLD_WRITEABLE
    var prop2: Int = 0
        set(value) { field = value or MODE_WORLD_READABLE }

    companion object {
        val inCompanion = MODE_WORLD_READABLE
    }

    fun f(x: Int, y: Int?) {
        val i = x infixOp MODE_WORLD_READABLE
        val j = x MODE_WORLD_READABLE y
        val k = -MODE_WORLD_READABLE
        val l = y ?: MODE_WORLD_READABLE
        val m = if (x == MODE_WORLD_READABLE) 1 else if (x > Context.MODE_WORLD_WRITEABLE) 2 else 3
        val n = when { x == MODE_WORLD_READABLE -> 1; else -> 0 }
        val o = when (x) { MODE_WORLD_READABLE, Context.MODE_WORLD_WRITEABLE -> 1; in MODE_WORLD_READABLE..3 -> 2; else -> 0 }
        val p = try { MODE_WORLD_READABLE } catch (e: Exception) { Context.MODE_WORLD_WRITEABLE } finally { MODE_WORLD_READABLE }
        val q = run { MODE_WORLD_READABLE }
        val r = object { val z = MODE_WORLD_READABLE; fun g() = Context.MODE_WORLD_WRITEABLE }
        fun local(d: Int = MODE_WORLD_READABLE) = d
        val s = "a${MODE_WORLD_READABLE}b$MODE_WORLD_READABLE"
        val t = """${Context.MODE_WORLD_WRITEABLE}"""
        val u = listOf(1)[MODE_WORLD_READABLE]
        val v = MODE_WORLD_READABLE?.toString()
        val w = (Context::MODE_WORLD_READABLE)
        val xx = Context.MODE_WORLD_READABLE::class
        val yy = c.MODE_WORLD_READABLE
        val zz = super.hashCode() + MODE_WORLD_READABLE
        val typed: @Mode(MODE_WORLD_READABLE) Int = 1
        val lbl = run label@{ return@label MODE_WORLD_READABLE }
        val (MODE_WORLD_READABLE, b2) = Pair(1, 2)
        for (MODE_WORLD_WRITEABLE in 0..1) {}
        listOf(1).forEach { MODE_WORLD_READABLE -> println(MODE_WORLD_READABLE) }
        x.apply { this@Holder.c.MODE_WORLD_WRITEABLE }
        val fn = fun(): Int = MODE_WORLD_READABLE
        `MODE_WORLD_WRITEABLE`.toString()
        Context.`MODE_WORLD_READABLE`
        MODE_WORLD_READABLE.also { it }
        val ref = ::`MODE_WORLD_READABLE`
        val e = E.A
    }

    infix fun Int.infixOp(o: Int) = this + o
    infix fun Int.MODE_WORLD_READABLE(o: Int?) = this
}

enum class E(val v: Int) {
    A(MODE_WORLD_READABLE),
    B(Context.MODE_WORLD_WRITEABLE) {
        override fun g() = MODE_WORLD_READABLE
    };

    open fun g() = 0
}

object Obj {
    const val C = Context.MODE_WORLD_READABLE
}

val top = MODE_WORLD_READABLE

fun expr() = MODE_WORLD_READABLE

fun <T : Any> gen(t: T = MODE_WORLD_READABLE as T) = t
