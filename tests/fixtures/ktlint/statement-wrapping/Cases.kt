package cases

fun a() { foo() }

fun b() {
    foo() }

fun c() { foo()
}

fun d() {}

val e = listOf(1).map { it }

val f = listOf(1).map { foo(); bar() }

val g = listOf(1).map { x -> foo(); bar() }

val h = listOf(1).map { foo() /* c */ }

val i = listOf(1).map { /* only */ }

val j = listOf(1).map {
    foo() }

class K { val a = 1 }

class L {
    val a = 1 }

enum class M { A, B }

enum class N { A, B; }

enum class O { A, B; fun f() = 1 }

@Ann enum class P { A,
    B }

enum class Q {
    A, B;

    fun f() = 1
}

val r = when (x) { 1 -> 2 else -> 3 }

val s = when (x) {
    1 -> 2
    else -> 3 }

fun t() {
    val a = 1; val b = 2
    val c = 3;
    val d = 4; // comment
    foo(); /* c */ bar()
}

fun u() { /* c
*/ foo() }

class V {}

object W { val a = 1 }

val x = object { val a = 1 }

fun y() = run { a ->
    1 }
