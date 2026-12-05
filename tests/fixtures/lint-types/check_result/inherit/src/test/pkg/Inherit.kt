package test.pkg

import androidx.annotation.CheckResult
import com.google.errorprone.annotations.CanIgnoreReturnValue
import com.google.errorprone.annotations.CheckReturnValue
import org.jetbrains.annotations.Contract

interface Source {
    @CheckResult
    fun read(): Int

    @CheckResult
    fun <T> convert(value: T): T

    fun plain(): Int
}

open class Base : Source {
    override fun read(): Int = 1

    override fun <T> convert(value: T): T = value

    override fun plain(): Int = 2

    @CheckResult
    open fun own(): Int = 3

    @CheckResult
    open fun overload(a: Int): Int = a

    open fun overload(a: String): Int = 0
}

class Derived : Base() {
    override fun read(): Int = 4

    override fun own(): Int = 5

    override fun overload(a: Int): Int = 6

    @CheckResult
    override fun plain(): Int = 7
}

@CheckReturnValue
open class Checked {
    fun value(): Int = 1

    fun unit() {
    }

    @CanIgnoreReturnValue
    fun ignorable(): Int = 2

    @CheckResult
    fun both(): Int = 3

    class Nested {
        fun nestedValue(): Int = 4

        @CanIgnoreReturnValue
        fun nestedIgnorable(): Int = 5
    }

    companion object {
        fun create(): Checked = Checked()
    }
}

class CheckedChild : Checked() {
    fun childValue(): Int = 6
}

@CanIgnoreReturnValue
class Ignorable {
    fun value(): Int = 1

    @CheckResult
    fun checked(): Int = 2

    @CheckReturnValue
    fun checkedToo(): Int = 3
}

annotation class CheckResult2

@Target(AnnotationTarget.FUNCTION)
annotation class CheckReturnValue

@CheckResult
annotation class Marked

class Custom {
    @test.pkg.CheckReturnValue
    fun sameSimpleName(): Int = 1

    @CheckResult2
    fun otherName(): Int = 2

    @Marked
    fun throughAnnotation(): Int = 3

    @Contract(pure = true)
    fun pure(): Int = 4

    @Contract(pure = false)
    fun impure(): Int = 5

    @Contract("_ -> new")
    fun contractOnly(a: Int): Int = a

    @get:CheckResult
    val property: Int
        get() = 6

    @CheckResult
    val function: () -> Int = { 7 }
}

fun inherited(source: Source, base: Base, derived: Derived) {
    source.read()
    source.convert(1)
    source.plain()
    base.read()
    base.convert("a")
    base.plain()
    base.own()
    base.overload(1)
    base.overload("a")
    derived.read()
    derived.own()
    derived.overload(1)
    derived.overload("a")
    derived.plain()
    derived.convert(2)
}

fun classLevel(checked: Checked, nested: Checked.Nested, child: CheckedChild, ignorable: Ignorable) {
    checked.value()
    checked.unit()
    checked.ignorable()
    checked.both()
    checked.toString()
    checked.hashCode()
    nested.nestedValue()
    nested.nestedIgnorable()
    Checked.create()
    Checked()
    child.value()
    child.childValue()
    child.ignorable()
    ignorable.value()
    ignorable.checked()
    ignorable.checkedToo()
}

fun custom(custom: Custom) {
    custom.sameSimpleName()
    custom.otherName()
    custom.throughAnnotation()
    custom.pure()
    custom.impure()
    custom.contractOnly(1)
    custom.property
    custom.function()
}
