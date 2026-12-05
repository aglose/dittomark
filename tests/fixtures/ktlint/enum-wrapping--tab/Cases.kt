package cases

enum class A { X, Y }

enum class B { X,
    Y }

enum class C {
    X, Y,
}

enum class D {
    X,
    Y,
    ;

    fun f() = 1
}

enum class E {
    X,
    Y;
    fun f() = 1
}

enum class F { @Ann X, Y }

enum class G { /* c */ X, Y }

enum class H {
    // comment
    X,
    Y,
}

enum class I { X, Y;

    // comment
    fun f() = 1 }

class J {
    enum class K {
        X,
        Y
        }
}

enum class L { X, Y, /* trailing */ }

enum class M {
    X, // x
    Y,
}

enum class N(val a: Int) {
    X(1), Y(2);

    val b = 1
}
