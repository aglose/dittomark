package com.example

import androidx.compose.runtime.CompositionLocal
import androidx.compose.runtime.compositionLocalOf

// A constructor property is a parameter to lint, and a local property is not looked at.
class Holder(val constructorProperty: CompositionLocal<Int>, plain: CompositionLocal<Int>) {
    val member = compositionLocalOf { 0 }
    val LocalMember = compositionLocalOf { 0 }
    val memberTyped: CompositionLocal<Int> = plain
    val memberGetter: CompositionLocal<Int> get() = LocalGood

    // Assigned in `init`: a field, when an accessor is the default one. Saying `field` in the
    // accessors makes no field for lint.
    val initInBlock: CompositionLocal<Int>
    val valGetterField: CompositionLocal<Int>
        get() = field
    var varGetterOnly: CompositionLocal<Int>
        get() = LocalGood
    var varBothNoField: CompositionLocal<Int>
        get() = LocalGood
        set(value) {}
    var varBothWithField: CompositionLocal<Int>
        get() = field
        set(value) {}
    var varBothSetterField: CompositionLocal<Int>
        get() = LocalGood
        set(value) {
            field = value
        }
    var varSetterOnly: CompositionLocal<Int>
        set(value) {}
    var varDefaultAccessors: CompositionLocal<Int>
        get
        private set
    lateinit var lateOne: CompositionLocal<Int>

    init {
        initInBlock = plain
        varGetterOnly = plain
        varBothWithField = plain
        varBothSetterField = plain
        varSetterOnly = plain
        varDefaultAccessors = plain
    }

    companion object {
        val inCompanion = compositionLocalOf { 0 }
        val LocalInCompanion = compositionLocalOf { 0 }

        @JvmStatic
        val staticInCompanion = compositionLocalOf { 0 }
    }

    fun f(parameter: CompositionLocal<Int>) {
        val local = compositionLocalOf { 0 }
        val localTyped: CompositionLocal<Int> = local
        val o = object {
            val inObjectLiteral = compositionLocalOf { 0 }
        }
    }
}

object Obj {
    val inObject = compositionLocalOf { 0 }
}

interface HasLocal {
    val abstractLocal: CompositionLocal<Int>

    val withGetter: CompositionLocal<Int>
        get() = LocalGood

    companion object {
        val inInterfaceCompanion = compositionLocalOf { 0 }
    }
}

abstract class AbstractHolder {
    abstract val abstractBad: CompositionLocal<Int>
    abstract var abstractVar: CompositionLocal<Int>
    open val openBad: CompositionLocal<Int> = LocalGood
}

class Impl : HasLocal {
    override val abstractLocal: CompositionLocal<Int> = LocalGood
}

class ImplGetter : HasLocal {
    override val abstractLocal: CompositionLocal<Int>
        get() = LocalGood
}

enum class E(val x: Int) {
    A(1);

    val enumMember = compositionLocalOf { 0 }
}

expect val expectBad: CompositionLocal<Int>

actual val actualBad: CompositionLocal<Int> = LocalGood

expect class ExpectHolder {
    val inExpectClass: CompositionLocal<Int>
}

external val externalBad: CompositionLocal<Int>
