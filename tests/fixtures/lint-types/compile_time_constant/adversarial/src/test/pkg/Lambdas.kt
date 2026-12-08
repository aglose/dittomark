package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

fun lg(@CompileTimeConstant msg: String) {}

inline fun <T> wrap(block: () -> T): T = block()

fun lambdas(@CompileTimeConstant good: String, bad: String, items: List<String>) {
    items.forEach { lg(it) }
    items.forEach { s -> lg(s) }
    run { lg(good) }
    wrap { lg(bad) }
    val f = fun(s: String) { lg(s) }
    val g: (String) -> Unit = { lg(it) }
    items.forEachIndexed { i, s -> lg("$i") }
    items.map { (a) -> a }.forEach { lg("$it") }
    lg("$good")
    lg("${good}x")
    lg("$good$bad")
    lg(if (bad.isEmpty()) { "a" } else { bad })
    lg(if (bad.isEmpty()) good else "x")
    lg(good + "x")
    lg(bad.length.toString())
    lg(bad.length + 1 > 2)
}

fun suppressed(p: String) {
    @Suppress("CompileTimeConstant")
    lg(p)
    @android.annotation.SuppressLint("CompileTimeConstant")
    val x = lg(p)
}

@Suppress("CompileTimeConstant")
fun suppressedFun(p: String) {
    lg(p)
}

fun unresolved(p: String) {
    lg(unknownThing)
    lg(unknownFn())
    unknownCall(p)
    lg(p.unknownProp)
    lg(Missing.X)
}

enum class Level { A, B }

fun enumsAndClasses(p: String) {
    lg(Level.A.name)
    lg(Level::class.java.name)
    lg(java.io.File.separator)
    lg(Int.MAX_VALUE.toString())
    lg(Level.A.toString())
}
