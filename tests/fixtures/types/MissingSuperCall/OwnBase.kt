package own1

import androidx.annotation.CallSuper
import javax.annotation.OverridingMethodsMustInvokeSuper
import androidx.annotation.CallSuper as Must

open class Base {
    @CallSuper
    open fun plain() {}

    @CallSuper
    open fun withArg(a: Int) {}

    @CallSuper
    open fun withArg(a: String) {}

    @OverridingMethodsMustInvokeSuper
    open fun javax() {}

    @androidx.annotation.CallSuper
    open fun qualified() {}

    @Must
    open fun aliased() {}

    @CallSuper
    open fun generic(a: List<String>) {}

    @CallSuper
    open suspend fun suspending() {}

    @CallSuper
    open fun <T> typeParam(t: T) {}

    open fun notAnnotated() {}

    @CallSuper
    open fun withDefault(a: Int = 1) {}

    @Suppress("x")
    open fun other() {}
}

interface Face {
    @CallSuper
    fun face() {}
}

interface Face2 {
    fun face() {}
}

abstract class Abstract {
    @CallSuper
    abstract fun abstractOne()
}

open class Middle : Base() {
    override fun plain() {
        super.plain()
    }
    @CallSuper
    override fun withArg(a: Int) {
        super.withArg(a)
    }
}

class Generic<T> {
    @CallSuper
    open fun gen(t: T) {}
}
