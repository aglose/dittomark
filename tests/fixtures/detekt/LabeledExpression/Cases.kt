@file:Suppress("unused")

package cases.labeled

// ---- detekt's own cases (LabeledExpressionSpec) ----

fun breakAndContinue() {
    loop@ for (i in 1..3) {
        for (j in 1..3) {
            if (j == 4) break@loop
            if (j == 5) continue@loop
        }
    }
}

fun implicitReturnLabel(range: IntRange) {
    range.forEach {
        if (it == 5) return@forEach
        println(it)
    }
}

fun explicitReturnLabel(range: IntRange) {
    range.forEach label@{
        if (it == 5) return@label
        println(it)
    }
}

class Outer1 {
    inner class Inner {
        fun f() {
            val i = this@Inner
            emptyList<Int>().forEach Outer1@{
                // references forEach label and not outer class
                if (it == 5) return@Outer1
                println(it)
            }
        }
    }
}

class Outer2 {
    inner class Inner {
        fun f() {
            print(this@Outer2)
        }
    }
}

class Outer3 {
    inner class Inner {
        fun Int.f() {
            print(this@Inner)
            print(this@Outer3)
        }
    }
}

class Outer4 {
    class Nested {
        fun Int.f() {
            print(this@Nested)
        }
    }
}

class Outer5 {
    inner class Inner {
        inner class InnerInner {
            fun f() {
                print(this@Outer5)
                print(this@Inner)
            }
            fun Int.f() {
                print(this@Inner)
                print(this@InnerInner)
            }
        }
    }
}

fun excluded() {
    loop@ for (i in 1..5) {}
}

// ---- every expression that can carry a label ----

open class Base { open fun g() {} }

class Kinds : Base() {
    fun all(list: List<Int>): Int {
        outer@ while (true) { // labeled expression
            inner@ do { // labeled expression
                break@inner
            } while (true)
            continue@outer
        }
        list.forEach { return@forEach }
        list.map lit@{ return@lit it }
        val l = named@{ 1 }
        val r = run block@{ return@block 2 }
        `quoted label`@ for (i in list) { break@`quoted label` }
        lab1@ lab2@ for (i in list) { }
        return@all 1
    }

    inner class Inner {
        override fun toString(): String {
            super@Kinds.g() // `super` with a label is always reported
            super<Any>@Inner.toString()
            return ""
        }
    }

    fun unlabeled(list: List<Int>) {
        for (i in list) { if (i > 1) break else continue }
        val t = this
        super.g()
        return
    }
}

// ---- `this@…` ----

fun String.topLevelExtension() {
    print(this@topLevelExtension) // not in a class: never reported
    with(1) { print(this@with) }
    apply { print(this@apply) }
}

object TopObject {
    fun f() {
        print(this@TopObject) // an object is not a class: there is no containing class, so no report
        "".apply { print(this@apply) }
    }
}

class ThisLabels {
    fun plain() {
        print(this@ThisLabels) // the class itself, not inner: allowed
        "".apply { print(this@apply) } // a lambda's receiver in a class: reported
        with("") { print(this@with) }
        "".run { print(this@ThisLabels) }
    }

    fun String.extension() {
        print(this@extension) // the function's own label in a class: reported
        print(this@ThisLabels)
    }

    val property = "".apply { print(this@apply) } // reported
    val self = this@ThisLabels

    object Nested {
        fun f() {
            print(this@Nested) // the containing class is ThisLabels: `Nested` is not it
            print(this@ThisLabels)
        }
    }

    companion object {
        fun f() {
            print(this@Companion) // reported
            print(this@ThisLabels)
        }
    }

    inner class Inner {
        fun plain() {
            print(this@Inner) // an inner class naming itself: reported
            print(this@ThisLabels)
            print(this@`ThisLabels`) // the quotes are not part of the name
        }

        fun String.extension() {
            print(this@Inner) // allowed in an extension function
            print(this@extension) // reported
        }

        val inLambdaInExtension = fun String.() {
            print(this@Inner) // the anonymous function is an extension: allowed
        }

        fun withLocalExtension() {
            fun Int.local() {
                print(this@Inner) // the nearest function is an extension: allowed
            }
            val lambda: String.() -> Unit = {
                print(this@Inner) // the nearest function is `withLocalExtension`: reported
            }
        }

        val inProperty = this@Inner // no function around: reported

        val String.inExtensionProperty: Any
            get() = this@Inner // a property accessor is not a function: reported
    }

    class NestedClass {
        fun f() {
            print(this@NestedClass)
            print(this@ThisLabels) // does not compile, but named after an outer class: allowed
        }
    }

    fun inObjectLiteral() {
        val o = object : Runnable {
            override fun run() {
                print(this@ThisLabels) // the containing class is still ThisLabels: allowed
            }
        }
    }
}

fun String.extensionAroundClass() {
    class Local {
        inner class Inner {
            val p = this@Inner // the nearest function is the extension around the classes: allowed
            val q = this@extensionAroundClass // reported
        }
    }
}

enum class Entries {
    FIRST {
        override fun f() {
            print(this@FIRST) // an enum entry is a class: allowed
            print(this@Entries)
            "".apply { print(this@apply) } // reported
        }
    };

    open fun f() {
        print(this@Entries)
    }
}

interface Face {
    fun f() {
        print(this@Face)
    }
}

class Suppressions {
    @Suppress("LabeledExpression")
    fun suppressed(list: List<Int>) {
        list.forEach { return@forEach }
    }

    fun notSuppressed(list: List<Int>) {
        list.forEach { return@forEach }
    }
}
