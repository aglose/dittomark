package com.example

import android.content.Context.MODE_WORLD_READABLE

@Target(AnnotationTarget.PROPERTY)
annotation class PropOnly(val v: Int)

annotation class Dflt(val v: Int)

class U(@Unresolved(MODE_WORLD_READABLE) val a: Int, @Unresolved(MODE_WORLD_READABLE) b: Int, @PropOnly(MODE_WORLD_READABLE) val c: Int, @Dflt(MODE_WORLD_READABLE) var d: Int) {
    @Unresolved(MODE_WORLD_READABLE) fun f(@Unresolved(MODE_WORLD_READABLE) p: Int) {
        val x = @Unresolved(MODE_WORLD_READABLE) p
        for (@Dflt(MODE_WORLD_READABLE) i in 0..1) {}
        val (@Dflt(MODE_WORLD_READABLE) q, r) = Pair(1, 2)
        listOf(1).map { @Dflt(MODE_WORLD_READABLE) it }
        val l = @Dflt(MODE_WORLD_READABLE) { 1 }
    }
    @field:Unresolved(MODE_WORLD_READABLE) val g = 1
    @get:Unresolved(MODE_WORLD_READABLE) val h = 1
    @property:Dflt(MODE_WORLD_READABLE) val i = 1
    @param:Unresolved(MODE_WORLD_READABLE) val j = 1
    var k = 1
        @Unresolved(MODE_WORLD_READABLE) set(@Unresolved(MODE_WORLD_READABLE) v) { field = v }
}

@Unresolved(MODE_WORLD_READABLE) class UC
@Unresolved(MODE_WORLD_READABLE) object UO
fun interface FI { @Unresolved(MODE_WORLD_READABLE) fun run() }

annotation class Mode2(val v: Int)

fun locals() {
    @Mode2(MODE_WORLD_READABLE) val annotatedLocal = 1
}
