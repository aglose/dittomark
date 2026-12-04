package com.example

import androidx.compose.runtime.Composable

interface Base {
    @Composable
    fun baseLower()

    @Composable
    fun BaseUpper(): Int

    @Composable
    fun Okay()

    @Composable
    fun okay(): Int
}

// An override is named by what it overrides.
class Impl : Base {
    @Composable
    override fun baseLower() {}

    @Composable
    override fun BaseUpper(): Int = 1

    @Composable
    override fun Okay() {}

    @Composable
    override fun okay(): Int = 1

    @Composable
    fun memberLower() {}

    @Composable
    private fun PrivateUpperInt(): Int = 1

    companion object {
        @Composable
        fun companionLower() {}

        @Composable
        @JvmStatic
        fun StaticUpperInt(): Int = 1
    }

    class Nested {
        @Composable
        fun nestedLower() {}
    }

    inner class Inner {
        @Composable
        fun InnerUpperInt(): Int = 1
    }
}

object Obj {
    @Composable
    fun objLower() {}

    @Composable
    fun ObjUpper() {}
}

abstract class Abs {
    @Composable
    abstract fun abstractLower()

    @Composable
    open fun openLower() {}

    @Composable
    protected abstract fun AbstractUpperInt(): Int

    @Composable
    abstract fun AbstractFine()
}

enum class En {
    A {
        @Composable
        override fun inEntry() {}

        @Composable
        fun entryOwn() {}
    };

    @Composable
    open fun inEntry() {}
}

fun interface Slot {
    @Composable
    fun content()
}

// A local function is not a method to lint (it is a lambda held in a variable); a function of a
// local class or of an object expression is one.
@Composable
fun Outer() {
    @Composable
    fun localLower() {}

    @Composable
    fun LocalUpperInt(): Int = 1

    val anonymous = @Composable fun() {}
    val lambda = @Composable {}
    val o = object {
        @Composable
        fun inObjectLiteral() {}
    }

    class LocalClass {
        @Composable
        fun inLocalClass() {}

        @Composable
        fun InLocalClassInt(): Int = 1
    }
}

val holder = object {
    @Composable
    fun inTopLevelObjectLiteral() {}
}
