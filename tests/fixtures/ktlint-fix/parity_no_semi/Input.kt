package test.pkg

import a.b.C;

fun f() {
    val a = 1;
    val b = 2 ;
    val c = 3; val d = 4
    val e = 5;val g = 6
    foo(); // c
    foo() ; // c
    for (i in 1..2) ;
    while (a < b);
    if (a < b) ;
    ; foo()
    bar()
    ;
    baz() ;
    // c
    qux() /* c */ ;
}

enum class E {
    A, B;
}

enum class E2 {
    A, B;

    fun f() = 1;
}

enum class E3 {
    A,
    B, // c
    ;
}

enum class E4 {
    ;
    fun f() = 1
}

class K {
    val x = 1;
    companion object;
};

fun g() = 1;
