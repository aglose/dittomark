package com.example

import androidx.annotation.NonNull
import androidx.annotation.Nullable
import androidx.annotation.Nullable as MaybeNull
import javax.annotation.Nonnull
import org.jetbrains.annotations.NotNull

typealias MaybeString = String?

class N<T>(@Nullable val ctor: String, @NonNull val ctor2: Int?) {
    @Nullable var a: String = ""
    @NonNull val b: String? = null
    @Nonnull val e: String = ""
    @javax.annotation.Nullable val f: String = ""
    @get:Nullable val g: String = ""
    @NonNull val j: T? = null
    @NonNull val k: T = TODO()
    @Nullable lateinit var l: String
    @Nullable val withGetter: String get() = ""
    @MaybeNull val aliased: Int = 1
    @NonNull val alias: MaybeString = null
    @field:Nullable val field: String = ""
    var s: String? = ""
        set(@NonNull v) { field = v }

    constructor(@Nullable x: String) : this(x, 1)

    @Nullable fun m(@Nullable q: String, @androidx.annotation.Nullable r: Any): String = ""
    fun m3(@NonNull p: String?): Unit = Unit
    @Nullable fun block(@Nullable q: String) {}
    @NonNull fun unit(): Unit {}
    fun <R> generic(@NonNull r: R?, @Nullable s: R): R = TODO()
    fun local() {
        @Nullable val x: String = ""
        val l = { @NonNull y: String? -> y }
        fun inner(@Nullable z: String) {}
    }
}

@Nullable
fun top(): String = ""

fun top2(@NonNull a: String?): String? = null
