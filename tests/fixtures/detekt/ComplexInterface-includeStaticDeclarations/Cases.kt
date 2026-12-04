@file:Suppress("unused")

package cases.complexinterface

// With allowedDefinitions = 3. detekt's own cases (ComplexInterfaceSpec) first.

interface Members { // 4
    fun f1()
    fun f2()
    val i1: Int
    fun fImpl() {}
}

class Wrapper {
    interface Nested { // 4
        fun f1()
        fun f2()
        val i1: Int
        fun fImpl() {}
    }
}

interface WithStatic { // 1, with includeStaticDeclarations 4
    fun f1()
    companion object {
        fun sf() = 0
        const val c = 0
        val v = 0
    }
}

interface PrivateFunction { // 3, with includePrivateDeclarations 4
    fun f1()
    fun f2()
    val i1: Int
    private fun fImpl() {}
}

interface PrivateProperty { // 3, with includePrivateDeclarations 4
    fun f1()
    fun f2()
    private val i1: Int
        get() = 42
    fun fImpl() {}
}

interface Overloaded { // 4, with ignoreOverloaded 3
    fun f1()
    fun f1(i: Int)
    val i1: Int
    fun fImpl() {}
}

interface OverloadedOtherReceiver { // 4, also with ignoreOverloaded
    fun f1()
    fun String.f1(i: Int)
    val i1: Int
    fun fImpl() {}
}

interface OverloadedSameReceiver { // 4, with ignoreOverloaded 3
    fun String.f1()
    fun String.f1(i: Int)
    val i1: Int
    fun fImpl() {}
}

interface Simple { // 3
    fun f()
    fun fImpl() {
        val x = 0 // should not report
    }

    val i: Int
    // a comment shouldn't be detected
}

interface SimpleWithCompanion { // 1, with includeStaticDeclarations 3
    fun f()

    companion object {
        fun sf() = 0
        const val c = 0
    }
}

interface Empty

interface ExactlyAllowed{
    fun func1()
    fun func2()
    fun func3()
}

// ---- what is a definition ----

interface OnlyFunctionsAndProperties { // 3: classes, objects and type aliases are not definitions
    fun f1()
    val p1: Int
    var p2: Int
    class NestedClass
    interface NestedInterface
    object NestedObject
    enum class NestedEnum { A, B }
    annotation class NestedAnnotation
}

interface PropertyShapes { // 4
    val p1: Int
    var p2: String
    val p3: Int get() = 1
    val String.p4: Int get() = length
}

fun interface FunInterface { // 4
    fun f1()
    fun f2() {}
    fun f3() {}
    fun f4() {}
}

sealed interface SealedInterface { // 4
    fun f1()
    fun f2()
    fun f3()
    fun f4()
}

private interface `Quoted Name` { // 4: the name is given without the backticks
    fun f1()
    fun f2()
    fun f3()
    fun f4()
}

/** A doc comment does not move the finding: it is at the name. */
@Suppress("SomethingElse")
internal interface Documented<T : Any> : Empty where T : Comparable<T> { // 4
    fun f1()
    fun f2()
    fun f3()
    fun f4()
}

@Suppress("ComplexInterface")
interface Suppressed {
    fun f1()
    fun f2()
    fun f3()
    fun f4()
}

abstract class NotAnInterface {
    abstract fun f1()
    abstract fun f2()
    abstract fun f3()
    abstract fun f4()
}

object NotAnInterfaceEither {
    fun f1() {}
    fun f2() {}
    fun f3() {}
    fun f4() {}
}

enum class EnumWithEntries {
    A {
        override fun f1() {}
        override fun f2() {}
        override fun f3() {}
        override fun f4() {}
    };

    abstract fun f1()
    abstract fun f2()
    abstract fun f3()
    abstract fun f4()
}

// ---- visibility ----

interface Visibilities { // 3, with includePrivateDeclarations 5: only `private` is private
    fun f1()
    public fun f2()
    val p1: Int
    private fun f3() {}
    private val p2: Int get() = 1
    @Suppress("x") private
    fun f4() {}
}

interface AllPrivate { // 0, with includePrivateDeclarations 4
    private fun f1() {}
    private fun f2() {}
    private fun f3() {}
    private fun f4() {}
}

// ---- companions ----

interface NamedCompanion { // 2, with includeStaticDeclarations 4
    fun f1()
    fun f2()
    companion object Named {
        fun sf1() = 0
        val sv = 0
        private fun hidden() = 0
        object Deeper { fun notCounted() = 0 }
    }
}

interface PlainObjectIsNotStatic { // 2, also with includeStaticDeclarations
    fun f1()
    fun f2()
    object Plain {
        fun sf1() = 0
        fun sf2() = 0
        fun sf3() = 0
    }
}

interface CompanionWithoutBody { // 3
    fun f1()
    fun f2()
    fun f3()
    companion object
}

interface CompanionOnly { // 0, with includeStaticDeclarations 4
    companion object {
        fun sf1() = 0
        fun sf2() = 0
        const val C1 = 0
        const val C2 = 0
    }
}

interface CompanionPrivates { // 2, with includeStaticDeclarations 3, with both 5
    fun f1()
    fun f2()
    companion object {
        fun sf1() = 0
        private fun sf2() = 0
        private const val C1 = 0
    }
}

// ---- overloads ----

interface OverloadKeys { // with ignoreOverloaded: one per name, or per receiver text and name
    fun f()
    fun f(a: Int)
    fun <T> f(a: T)
    fun String.f()
    fun String.f(a: Int)
    fun String?.f()
    fun kotlin.String.f()
    fun List<String>.f()
    fun List< String >.f()
    fun Int.f()
    fun g()
}

interface OverloadKeyCollision { // with ignoreOverloaded 3: the quoted name is the same string as receiver.name
    fun `String.f`()
    fun String.f()
    fun `f`()
    fun f(a: Int)
    val p: Int
}

interface OverloadedProperties { // properties always count each
    val p: Int
    val String.p: Int
    val Int.p: Int
    fun f()
    fun f(a: Int)
}

interface StaticOverloads { // 2; companion members are counted on their own: f once here and once there
    fun f()
    fun f(a: Int)
    val p: Int
    companion object {
        fun f() = 0
        fun f(a: Int) = 0
        fun f(a: String) = 0
    }
}
