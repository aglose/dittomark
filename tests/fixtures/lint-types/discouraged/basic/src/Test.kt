package test.pkg

import androidx.annotation.Discouraged
import java.util.Timer
import java.util.TimerTask
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit

open class Base {
    @Discouraged(message = "avoid foo")
    open fun foo() {}

    @Discouraged(message = "")
    fun blankMsg() {}
}

@Discouraged(message = "avoid BarClass")
open class BarClass {
    @Discouraged(message = "avoid field")
    @JvmField
    val badField: Int = 1
}

class Child : Base() {
    override fun foo() {}
}

class SubBar : BarClass()

fun test(
    b: Base,
    bar: BarClass,
    exec: ScheduledExecutorService,
    timer: Timer,
    r: Runnable,
    t: TimerTask
) {
    b.foo()
    b.blankMsg()
    val f = b::foo
    f()
    val v = bar.badField
    exec.scheduleAtFixedRate(r, 0L, 100L, TimeUnit.MILLISECONDS)
    timer.scheduleAtFixedRate(t, 0L, 100L)
}
