package test.pkg

import androidx.compose.runtime.Composable
import test.pkg.topFun as aliasedTopFun
import test.pkg.top as aliasedTop

@Composable
fun Uses(s: MyState, leaf: Leaf, mid: Mid, base: Base, impl: Impl, iface: Iface) {
    s.a
    s.b
    s.c()
    s.d
    s.d = 1
    s.e
    s.e = 2
    s.e += 1
    s.e++
    s.s
    s.s = 3
    s.plain
    s.plainFun()
    s.withArgs(1)
    s.withArgs(x = 1, y = "")
    s[0]
    s.get(0)
    s()
    s.invoke()
    s + s
    s.plus(s)
    leaf.f()
    mid.f()
    base.f()
    leaf.g
    mid.g
    base.g
    base.h()
    impl.i()
    impl.j
    iface.i()
    iface.j
    top
    topFun()
    aliasedTop
    aliasedTopFun()
    test.pkg.topFun()
    s.extFun()
    s.extProp
    Obj.o
    Obj.of()
    WithCompanion.co
    val fn = ::topFun
    s.let(MyState::c)
}

@Composable
fun MyState.Receiver() {
    a
    c()
    extFun()
    extProp
}

class Inside {
    @get:androidx.compose.runtime.annotation.FrequentlyChangingValue val q: Int get() = 1

    @Composable
    fun Content() {
        q
        this.q
    }
}
