package com.example

import android.content.Context.MODE_WORLD_READABLE
import android.content.Context.MODE_WORLD_WRITEABLE

@Target(AnnotationTarget.TYPE, AnnotationTarget.EXPRESSION, AnnotationTarget.FUNCTION, AnnotationTarget.VALUE_PARAMETER, AnnotationTarget.CLASS, AnnotationTarget.LOCAL_VARIABLE, AnnotationTarget.TYPEALIAS, AnnotationTarget.PROPERTY)
@Retention(AnnotationRetention.SOURCE)
annotation class TA(val v: Int)

open class Sup

typealias Alias = @TA(MODE_WORLD_READABLE) Int

class TypeAnnotated : @TA(MODE_WORLD_WRITEABLE) Sup() {
    fun ret(): @TA(MODE_WORLD_READABLE) Int = 1
    fun param(p: @TA(MODE_WORLD_READABLE) Int) = p
    fun generic(l: List<@TA(MODE_WORLD_READABLE) Int>) = l
    fun @TA(MODE_WORLD_READABLE) Int.ext() = this
    fun fnType(f: (@TA(MODE_WORLD_READABLE) Int) -> @TA(MODE_WORLD_WRITEABLE) Unit) = f
    fun casts(x: Any) {
        val a = x as @TA(MODE_WORLD_READABLE) Int
        val b = x is @TA(MODE_WORLD_READABLE) Int
        val c = x as? List<@TA(MODE_WORLD_WRITEABLE) String>
        val d = @TA(MODE_WORLD_READABLE) x
        val e = { y: @TA(MODE_WORLD_READABLE) Int -> y }
        try { } catch (t: @TA(MODE_WORLD_READABLE) Exception) { }
        val g = listOf<@TA(MODE_WORLD_READABLE) Int>()
        val h: (@TA(MODE_WORLD_WRITEABLE) Int)? = null
    }
    @TA(MODE_WORLD_READABLE) fun annotatedFun(@TA(MODE_WORLD_WRITEABLE) p: Int) {}
    @property:TA(MODE_WORLD_READABLE) val annotatedProp = 1
    val nullable: @TA(MODE_WORLD_READABLE) Int? = null
    val withGetter: Int
        get(): @TA(MODE_WORLD_READABLE) Int = 1
}

fun <T : @TA(MODE_WORLD_READABLE) Any> bound(t: T) = t
