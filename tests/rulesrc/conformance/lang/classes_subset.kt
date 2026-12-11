// classes.kt without changing an object's state (refused in rules: `shared-state`), and without
// reading a companion's `const val` before the companion is used: greenlight initialises the
// companion there (its initialisers run early: a stop in one stops the rule, never a finding more;
// docs/KNOWN-GAPS.md).
// Classes: constructor order (superclass first, then initialisers and init blocks in
// declaration order), virtual dispatch, super calls, interfaces with default methods,
// `super<I>`, data classes (toString, equals, hashCode, copy, componentN, destructuring), enums
// (constructor, members, entries, valueOf, ordinal, name, compareTo, when), objects and
// companions initialised on first use, `const val`, `by lazy` properties, a custom setter with
// `field`, a computed property, top-level properties.
// The IR is built by hand in src/rulesrc/eval_conformance.rs (`classes`).

open class Base(val name: String) {
    init {
        println("Base init $name")
    }

    open fun describe(): String = "Base($name)"

    fun hello(): String = "hello from ${describe()}"
}

class Derived(name: String, val extra: Int) : Base("D-$name") {
    val tag: String = "tag$extra"

    init {
        println("Derived init $tag")
    }

    val later = extra * 2

    init {
        println("later=$later")
    }

    override fun describe(): String = "Derived(${super.describe()}, $extra)"
}

interface Shape {
    fun area(): Int
    fun label(): String = "shape with area ${area()}"
}

class Square(val side: Int) : Shape {
    override fun area() = side * side
}

class Rect(val w: Int, val h: Int) : Shape {
    override fun area() = w * h
    override fun label() = "rect ${super<Shape>.label()}"
}

data class Point(val x: Int, val y: Int)

enum class Color(val rgb: String) {
    RED("f00"),
    GREEN("0f0"),
    BLUE("00f");

    fun hex() = "#$rgb"
}

object Registry {
    init {
        println("Registry init")
    }

    val count = 0

    fun next(): Int {
        return count + 1
    }
}

class WithCompanion {
    companion object {
        const val K = "k"
        val created = make()

        fun make(): String {
            println("companion init")
            return "made"
        }
    }
}

class Lazy1 {
    val v: String by lazy {
        println("computing")
        "lazy!"
    }
}

class Counter {
    var n = 0
        set(value) {
            println("set $value")
            field = value
        }
    val doubled get() = n * 2
}

val TOP = "top-" + Color.BLUE.hex()

fun main() {
    val d = Derived("x", 3)
    println(d.hello())
    println(d.name)
    val shapes = listOf(Square(3), Rect(2, 5))
    for (s in shapes) println(s.label())
    val p = Point(1, 2)
    val q = p.copy(y = 5)
    println(p)
    println(q)
    println(p == Point(1, 2))
    println(p == q)
    println(p.hashCode())
    val (a, b) = q
    println("$a $b")
    println(Color.GREEN.hex())
    println(Color.BLUE.ordinal)
    println(Color.RED.name)
    println(Color.entries)
    println(Color.valueOf("RED") == Color.RED)
    println(Color.RED < Color.BLUE)
    println(Color.GREEN)
    println("before registry")
    println(Registry.next())
    println(Registry.next())
    println("after const")
    println(WithCompanion.created)
    val l = Lazy1()
    println("made lazy")
    println(l.v)
    println(l.v)
    val c = Counter()
    c.n = 4
    c.n++
    println(c.doubled)
    val e = when (Color.RED) {
        Color.RED -> "r"
        Color.GREEN -> "g"
        Color.BLUE -> "b"
    }
    println(e)
    println(TOP)
}
