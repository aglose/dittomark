package fixtures

fun good() {}
fun Bad() {}
fun snake_case() {}
fun `backticked name`() {}
fun `fun`() {}
fun `object`() {}
fun éclair() {}
fun Éclair() {}
fun a1B2() {}
fun _private() {}

class Foo
fun Foo(): Foo = Foo()
fun Foo(x: Int) = Foo()
fun Foo(x: Long): Foo? = null
fun Foo(x: String): fixtures.Foo = Foo()
fun Bar(): Foo = Foo()
fun Baz() = Foo()
fun Qux() = listOf(1)
fun List(): List<Int> = emptyList()
fun Lazy() = lazy { 1 }

class Generic<T>
fun <T> Generic(): Generic<T> = Generic()

open class Base {
    open fun Open() {}
}

class Derived : Base() {
    override fun Open() {}
}

annotation class Composable
annotation class Preview

@Composable
fun MyComposable() {}

@Preview
@Composable
fun MyPreview() {}

@fixtures.Composable
fun QualifiedComposable() {}

@[Composable Preview]
fun BracketComposable() {}

annotation class unset

@unset
fun AnnotatedUnset() {}

@Suppress("FunctionName")
fun SuppressedByAlias() {}

@Suppress("ktlint:standard:function-naming")
fun SuppressedById() {}

fun String.Extension() {}

val anon = fun(x: Int) = x

interface I {
    fun Abstract()
}

fun outer() {
    fun Local() {}
}

fun test_underscored() {}
