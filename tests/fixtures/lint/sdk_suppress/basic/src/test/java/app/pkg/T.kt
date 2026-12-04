package app.pkg

import androidx.annotation.RequiresApi
import org.junit.Test
import junit.framework.TestCase

class T {
    @RequiresApi(26)
    @Test
    fun a() {}

    @RequiresApi(api = 26)
    fun helper() {}

    @RequiresApi(26)
    @Test
    internal fun internalTest() {}

    @RequiresApi(26)
    @Test
    private fun privateTest() {}

    @RequiresApi(26)
    @Test
    protected fun protectedTest() {}

    @RequiresApi(26)
    fun testNotTestCase() {}

    @androidx.annotation.RequiresApi(26)
    @org.junit.Test
    fun qualified() {}

    @RequiresApi(26)
    val prop: Int = 1

    @RequiresApi(26)
    @Test
    public fun explicitPublic() {}

    companion object {
        @RequiresApi(26)
        @Test
        fun inCompanion() {}
    }
}

@RequiresApi(26)
class C1 {
    @Test fun t() {}
}

@RequiresApi(26)
class C2 {
    fun t() {}
}

@RequiresApi(26)
class C3 : TestCase() {
    @RequiresApi(26)
    fun testFoo() {}
    @RequiresApi(26)
    fun other() {}
}

@RequiresApi(26)
internal class C4 {
    @Test fun t() {}
}

@RequiresApi(26)
object O {
    @Test fun t() {}
}

open class Base : TestCase()

@RequiresApi(26)
class Derived : Base() {
    @RequiresApi(26)
    fun testDerived() {}
}

@RequiresApi(26)
class WithInterface : Runnable {
    override fun run() {}
    @RequiresApi(26)
    fun testX() {}
}

@RequiresApi(26)
@Test
fun topLevel() {}

@RequiresApi(26)
abstract class Abs {
    @Test abstract fun t()
}

@RequiresApi(26)
interface Iface {
    @Test fun t() {}
}
