package com.example

import androidx.compose.runtime.Composable
import androidx.navigation3.runtime.NavEntry
import androidx.navigation3.scene.OverlayScene
import androidx.navigation3.scene.Scene

class PlainScene<T : Any>(
    override val key: Any,
    override val entries: List<NavEntry<T>>,
    override val previousEntries: List<NavEntry<T>>,
    override val content: @Composable () -> Unit,
) : Scene<T>

data class DataScene<T : Any>(
    override val key: Any,
    override val entries: List<NavEntry<T>>,
    override val previousEntries: List<NavEntry<T>>,
    override val content: @Composable () -> Unit,
) : Scene<T>

class OverridesBoth<T : Any> : Scene<T> {
    override fun equals(other: Any?): Boolean = other is OverridesBoth<*>
    override fun hashCode(): Int = 1
}

class OnlyEquals<T : Any> : Scene<T> {
    override fun equals(other: Any?): Boolean = other is OnlyEquals<*>
}

class OnlyHashCode<T : Any> : Scene<T> {
    override fun hashCode(): Int = 1
}

class WrongArity<T : Any> : Scene<T> {
    fun equals(a: Any?, b: Any?): Boolean = false
    fun hashCode(seed: Int): Int = seed
}

class OtherSignatures<T : Any> : Scene<T> {
    fun equals(other: Int): Boolean = false
    private fun hashCode(): Int = 2
}

class ExtensionEquals<T : Any> : Scene<T> {
    fun String.equals(): Boolean = false
    override fun hashCode(): Int = 1
}

abstract class BaseScene<T : Any> : Scene<T>

class FromBase<T : Any> : BaseScene<T>()

abstract class GoodBase<T : Any> : Scene<T> {
    override fun equals(other: Any?): Boolean = true
    override fun hashCode(): Int = 1
}

class FromGoodBase<T : Any> : GoodBase<T>()

data class DataFromBase<T : Any>(val x: Int) : BaseScene<T>()

interface MyScene<T : Any> : Scene<T>

class ImplementsMine<T : Any> : MyScene<T>

class Overlay<T : Any> : OverlayScene<T>

class FullyQualified<T : Any> : androidx.navigation3.scene.Scene<T>

object ObjectScene : Scene<Any>

val anonymous = object : Scene<Any> {}

class Outer {
    abstract class NestedBase<T : Any> : Scene<T>
    class NestedImpl<T : Any> : NestedBase<T>()
}

class FromNested<T : Any> : Outer.NestedBase<T>()

enum class EnumScene : Scene<Any> { A }

fun local() {
    class LocalScene : Scene<Any>
}

@Suppress("SceneEqualsHashCode")
class Suppressed<T : Any> : Scene<T>

class NotAScene<T : Any> : Comparable<T> {
    override fun compareTo(other: T): Int = 0
}

class Delegated<T : Any>(s: Scene<T>) : Scene<T> by s

class InternalEquals<T : Any> : Scene<T> {
    internal fun equals(other: Int): Boolean = false
    override fun hashCode(): Int = 1
}

class SuspendHashCode<T : Any> : Scene<T> {
    override fun equals(other: Any?): Boolean = false
    suspend fun hashCode(): Int = 1
}

class SuspendEquals<T : Any> : Scene<T> {
    suspend fun equals(): Boolean = false
    override fun hashCode(): Int = 1
}

class InCompanion<T : Any> : Scene<T> {
    companion object {
        fun equals(other: Any?): Boolean = false
        fun hashCode(): Int = 1
    }
}

class NestedClassMethods<T : Any> : Scene<T> {
    class Inner {
        override fun equals(other: Any?): Boolean = false
        override fun hashCode(): Int = 1
    }
}

class Implicit<T : Any> : Scene<T> {
    override fun equals(other: Any?) = false
    override fun hashCode() = 1
}
