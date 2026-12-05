package a.b;

import a.b.c;
import a.b.d

fun main() {
    fun name() { a(); return b };
    println(";");
    println();

    var x = 1; x++
    val y = 2;val z = 3
    if (true);
    while (true);
    for (i in 0..10);
    do {} while (true);
    foo(); // comment
    foo(); /* block */
    bar();
    // comment
}

class A {
    companion object;
}

enum class E1 { A, B; }

enum class E2 {
    A,
    B,
    ;

    fun f() {}
}

enum class E3 {
    ;
    fun f() {}
}

enum class E4 { ; }

interface I;

val v = object {};

class B
;

fun lambda() {
    run { a(); }
    run {
        a();
    };
}

annotation class Ann
fun g() {
    a();
    @Ann
    b()
}

fun h() {
    a()
    ;{ x: Int -> x }
}

val last = 1;
