package test.pkg

import androidx.compose.animation.core.Animatable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.annotation.RememberInComposition
import androidx.compose.runtime.remember
import androidx.compose.runtime.retain.retain
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.focus.FocusRequester

@RememberInComposition
fun make(): Int = 1

@get:RememberInComposition
val Token: Int get() = 1

class Token

@get:RememberInComposition
var tv: Int
    get() = 1
    set(value) {}

interface HasW {
    val w: Int
}

open class Priv {
    @get:RememberInComposition
    private val w: Int get() = 1
}

class SubPriv : Priv(), HasW {
    override val w = 2
}

interface A {
    @RememberInComposition
    fun f(): Int = 1
}

interface A3 : A {
    override fun f(): Int
}

class E : A3 {
    override fun f(): Int = 2
}

class D(a: A) : A by a

class Sec(x: Int) {
    @RememberInComposition
    constructor() : this(1)
}

class Outer {
    class Nested @RememberInComposition constructor()
    inner class Inner @RememberInComposition constructor()
    companion object {
        @RememberInComposition
        fun make(): Int = 1
    }
}

@JvmInline
value class V(val x: Int)

class WithV @RememberInComposition constructor(v: V)

@RememberInComposition
fun va(vararg xs: Int): Int = 1

@RememberInComposition
inline fun <reified T> rf(): Int = 1

class Impl : A {
    override fun f(): Int = super<A>.f()

    @Composable
    fun Content() {
        super<A>.f()
    }
}

@Composable
fun Wrap(content: @Composable () -> Unit) {}

@Composable
fun <T> GenWrap(t: T, content: @Composable (T) -> Unit) {}

class Scope

@Composable
fun Scoped(content: @Composable Scope.() -> Unit) {}

@Composable
fun Labeled() {
    Column label@{ make() }
    Wrap(content = label@{ make() })
    val l: @Composable () -> Unit = label@{ make() }
    val l2 = label@ @Composable { make() }
    Wrap(fun() { make() })
    Wrap(@Composable fun() { make() })
    Wrap(({ make() }))
    Wrap(content = { make() })
    GenWrap(1) { make() }
    Scoped { make() }
    Box { make() }
    val o = object { val x = run { make() } }
}

@Composable
fun Remembers() {
    retain { make() }
    rememberSaveable { make() }
    derivedStateOf { make() }
    remember { fun inner() = make(); inner() }
    remember { @Composable { make() } }
}

@Composable
fun Types(a: A, d: D, e: E, sp: SubPriv, outer: Outer) {
    val t: Token = Token()
    val k = Token::class
    listOf<Token>()
    if (t is Token) Unit
    "$Token"
    "${Token}"
    test.pkg.Token
    tv += 1
    tv = 3
    tv
    d.f()
    e.f()
    sp.w
    object : A { override fun f() = 3 }.f()
    Sec()
    Sec(2)
    Outer.Nested()
    outer.Inner()
    Outer.make()
    Outer.Companion.make()
    WithV(V(1))
    va(1, 2)
    va(*intArrayOf())
    rf<String>()
    ::make
    val m: () -> Int = ::make
    a.let { make() }
}

@Composable
fun AnimatableCases() {
    @Suppress("UnrememberedAnimatable")
    val a = Animatable(0f)
    @Suppress("UnrememberedAnimatable")
    val b = FocusRequester()
    //noinspection UnrememberedAnimatable

    val c = Animatable(0f)
    /* noinspection UnrememberedAnimatable */
    val d = Animatable(0f)
    @Suppress("UnrememberedMutableInteractionSource", "UnrememberedAnimatable")
    val e = MutableInteractionSource()
}

@Composable
@Suppress("RememberInComposition")
fun SuppressedFun() {
    make()
}

@Composable
fun Default(x: Int = make(), f: () -> Int = { make() }, g: @Composable () -> Int = { make() }) {}
