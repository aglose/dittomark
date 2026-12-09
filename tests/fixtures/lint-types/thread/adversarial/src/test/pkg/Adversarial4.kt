package test.pkg

import androidx.annotation.UiThread
import androidx.annotation.WorkerThread
import test.pkg.L as LL

@WorkerThread fun q(x: Any) {}
fun q(x: String) {}
@WorkerThread fun topW2(): Int = 1
@WorkerThread fun topW3() {}
@WorkerThread fun <T> T.gx(): T = this
@WorkerThread fun L?.nx() {}
@WorkerThread fun va(vararg xs: Int) {}
@WorkerThread @JvmOverloads fun jo(a: Int = 1, b: Int = 2) {}

open class OpenL {
    @WorkerThread fun ow() {}
}

class Shadows(val l: LL) : OpenL() {
    fun topW3() {}
    @UiThread fun h1() { q("s"); q(1) }
    @UiThread fun h2() { val topW2 = { 1 }; topW2() }
    @UiThread fun h3(topW2: () -> Int) { topW2() }
    @UiThread fun h4() { topW3() }
    @UiThread fun h5() { ow() }
    @UiThread fun h6() { 1.gx(); l.gx() }
    @UiThread fun h7(n: L?) { n.nx(); null.nx() }
    @UiThread fun h8() { va(); va(1, 2); va(*intArrayOf(1)) }
    @UiThread fun h9() { jo(); jo(b = 3) }
    inner class In {
        @UiThread fun i1() { ow(); l.w() }
    }
    @UiThread fun h10() { Runnable(::topW3) }
    @UiThread fun h11() {
        l
            .w()
    }
    @UiThread fun h12() { l.w(); l.w(); l.w() }
}

class Incomplete(val l: L) {
    @UiThread fun broken( { l.w() }
}
