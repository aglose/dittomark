@file:Suppress("UnrememberedAnimatable")

package test.pkg

import android.annotation.SuppressLint
import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.runtime.Composable
import androidx.compose.runtime.DisposableEffect
import androidx.compose.runtime.SideEffect
import androidx.compose.runtime.annotation.RememberInComposition
import androidx.compose.runtime.key
import androidx.compose.runtime.remember
import androidx.compose.ui.focus.FocusRequester

class Counter {
    @get:RememberInComposition
    var count: Int = 0
}

object Registry {
    @get:RememberInComposition
    val instance: Int get() = 1

    @RememberInComposition
    fun create(): Int = 1
}

class Ctor(@get:RememberInComposition val held: Int)

class Hidden @RememberInComposition constructor(val x: Int) {
    @Deprecated("old", level = DeprecationLevel.HIDDEN)
    constructor(x: Int, y: Int) : this(x)
}

interface Factory {
    @RememberInComposition
    fun create(): Int
}

class FactoryImpl : Factory {
    override fun create(): Int = 1
}

@RememberInComposition
fun <T> generic(t: T): T = t

@RememberInComposition
fun String.ext(): Int = 1

@Composable
fun Edges(counter: Counter, ctor: Ctor, factory: Factory, impl: FactoryImpl, nullable: Counter?) {
    counter.count
    counter.count = 1
    counter.count += 1
    counter.count++
    ++counter.count
    val c = counter.count + 1
    nullable?.count
    Registry.instance
    Registry.create()
    ctor.held
    Hidden(1)
    factory.create()
    impl.create()
    generic(1)
    generic<String>("a")
    "a".ext()
    "a".let { it.ext() }
    key(1) { FocusRequester() }
    SideEffect { FocusRequester() }
    DisposableEffect(1) { FocusRequester(); onDispose { } }
    val a = Animatable(0f)
    val m = MutableInteractionSource()
    // noinspection UnrememberedMutableInteractionSource
    val m2 = MutableInteractionSource()
    val m3 = MutableInteractionSource() //noinspection UnrememberedMutableInteractionSource
    val m4 = MutableInteractionSource()
    val f: () -> Unit = { FocusRequester() }
    val g = fun() { FocusRequester() }
    val h = @Composable fun() { FocusRequester() }
    val lazy by lazy { FocusRequester() }
    when (counter.count) {
        1 -> FocusRequester()
        else -> {}
    }
    try { FocusRequester() } finally { }
    remember(FocusRequester()) { 1 }
    listOf(FocusRequester())
}

@SuppressLint("UnrememberedMutableInteractionSource")
@Composable
fun Lint() {
    MutableInteractionSource()
    FocusRequester()
}

@Suppress("RememberInComposition")
class SuppressedClass {
    @Composable
    fun Content() {
        FocusRequester()
    }
}

@Composable
fun Locals() {
    class Local {
        val r = FocusRequester()
        @Composable
        fun Inner() { FocusRequester() }
    }
    val anon = object : Factory {
        override fun create(): Int = FocusRequester().hashCode()
    }
}

val topLevel = FocusRequester()

@Composable
fun Receiver(counter: Counter) {
    with(counter) {
        count
        count = 2
    }
    counter.apply { count }
    counter.run { this.count }
}

@Composable
fun Operators(counter: Counter) {
    counter.count -= 1
    counter.count *= 2
    counter.count--
    --counter.count
    -counter.count
    !(counter.count > 1)
    with(counter) {
        count += 1
        count++
        ++count
        count = count
    }
    Registry.apply { instance }
    test.pkg.Registry.instance
}

class WithCompanion {
    companion object {
        @get:RememberInComposition
        val shared: Int get() = 1
    }

    @Composable
    fun Content() {
        shared
        WithCompanion.shared
        Companion.shared
    }
}
