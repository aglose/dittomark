package cases

import kotlinx.coroutines.GlobalScope as GS
import java.lang.Integer as Int2

class Foo {
    fun bar() {}
    fun baz(): Foo = this
    var x = 1
}

// --- AlsoCouldBeApply ---
fun also2(foo: Foo, nullable: Foo?) {
    foo.also { it.bar() }.also { it.baz() }
    nullable?.also { it?.let { } }
    foo.also { (it.bar()) }
    foo.also { return@also it.bar() }
    foo.also { it.bar(); }
    foo.also {
        // comment
        it.bar()
        /* another */
        it.baz()
    }
    foo.also { it::class }
    foo.also { it.x = 2 }
    foo.also { it.x++ }
    foo.also { it.baz().bar() }
    foo.also { it.baz() as Foo }
    foo.also { it.baz() ?: it }
    foo.also { l@ it.bar() }
    foo.also { @Suppress("x") it.bar() }
    foo.also { it .bar() }
    foo.also { it
        .bar() }
    foo.also { it/* c */.bar() }
    foo.also { `it`.bar() }
    foo.also { this.bar() }
    foo.also { it.also { it.also { it.bar() } } }
    foo.also(fun(it: Foo) { it.bar() })
    foo.also { it -> it.bar() }
    foo.also { (a, b) -> a.bar() }
    foo.also { _ -> foo.bar() }
    foo.also { it.bar() } ?: foo.also { it.baz() }
    val v = foo.also { it.bar() }
    also { it.bar() }
    this.also { it.bar() }
    foo.baz().also { it.bar() }.baz()
    foo.also({ it.bar() }, { it.baz() })
    foo.also() { it.bar() }
    foo.also(*arrayOf()) { it.bar() }
    foo.apply { also { it.bar() } }
    foo.also { it?.bar()?.also { it.toString() } }
}

val topLevel = Foo().also { it.bar() }
