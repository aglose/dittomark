package fixtures.methodoverloading

class Seven {
    fun x() {}
    fun x(p0: Int) {}
    fun x(p0: Int, p1: Int) {}
    fun x(p0: Int, p1: Int, p2: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
}

class Six {
    fun x() {}
    fun x(p0: Int) {}
    fun x(p0: Int, p1: Int) {}
    fun x(p0: Int, p1: Int, p2: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
}

object SevenObject {
    fun x() {}
    fun x(p0: Int) {}
    fun x(p0: Int, p1: Int) {}
    fun x(p0: Int, p1: Int, p2: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
}

interface SevenInterface {
    fun x() {}
    fun x(p0: Int) {}
    fun x(p0: Int, p1: Int) {}
    fun x(p0: Int, p1: Int, p2: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
    fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
}

class TwoNames {
    fun a() {}
    fun a(p0: Int) {}
    fun a(p0: Int, p1: Int) {}
    fun a(p0: Int, p1: Int, p2: Int) {}
    fun a(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun a(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
    fun a(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
    fun b() {}
    fun b(p0: Int) {}
    fun b(p0: Int, p1: Int) {}
    fun b(p0: Int, p1: Int, p2: Int) {}
    fun b(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun b(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
    fun b(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
    fun b(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int, p6: Int) {}
    fun c() {}
    fun c(p0: Int) {}
    fun c(p0: Int, p1: Int) {}
    fun c(p0: Int, p1: Int, p2: Int) {}
    fun c(p0: Int, p1: Int, p2: Int, p3: Int) {}
    fun c(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
}

class Holder {
    /** Doc. */
    companion object {
        fun x() {}
        fun x(p0: Int) {}
        fun x(p0: Int, p1: Int) {}
        fun x(p0: Int, p1: Int, p2: Int) {}
        fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
        fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
        fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
    }

    val literal = object : Any() {
        fun x() {}
        fun x(p0: Int) {}
        fun x(p0: Int, p1: Int) {}
        fun x(p0: Int, p1: Int, p2: Int) {}
        fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
        fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
        fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
    }

    fun method() {
        val o = object : Any() {
            fun x() {}
            fun x(p0: Int) {}
            fun x(p0: Int, p1: Int) {}
            fun x(p0: Int, p1: Int, p2: Int) {}
            fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
            fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
            fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
        }
        class Local {
            fun x() {}
            fun x(p0: Int) {}
            fun x(p0: Int, p1: Int) {}
            fun x(p0: Int, p1: Int, p2: Int) {}
            fun x(p0: Int, p1: Int, p2: Int, p3: Int) {}
            fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
            fun x(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
        }
    }
}

enum class SevenEnum {
    A {
        fun x() {}
        fun x(p0: Int) {}
        fun x(p0: Int, p1: Int) {}
    },
    B {
        fun x() {}
        fun x(p0: Int) {}
        fun x(p0: Int, p1: Int) {}
    };

    fun x() {}
}

// Seven top-level overloads of an extension, six of a plain function of the same name.
fun String.ext() {}
fun String.ext(p0: Int) {}
fun String.ext(p0: Int, p1: Int) {}
fun String.ext(p0: Int, p1: Int, p2: Int) {}
fun String.ext(p0: Int, p1: Int, p2: Int, p3: Int) {}
fun String.ext(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
fun String.ext(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int, p5: Int) {}
fun ext() {}
fun ext(p0: Int) {}
fun ext(p0: Int, p1: Int) {}
fun ext(p0: Int, p1: Int, p2: Int) {}
fun ext(p0: Int, p1: Int, p2: Int, p3: Int) {}
fun ext(p0: Int, p1: Int, p2: Int, p3: Int, p4: Int) {}
