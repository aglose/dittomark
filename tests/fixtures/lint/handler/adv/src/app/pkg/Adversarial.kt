package app.pkg

import android.os.Handler
import android.os.Looper
import app.pkg.other.Base
import app.pkg.third.*

class Lexical {
    // The nested class beats the explicit import of app.pkg.other.Base.
    open inner class Base
    inner class UsesNested : Base()
}

class Lexical2 {
    open class Plain
    // The nested Plain beats the star import's Plain; StarH comes from the star import.
    inner class FromStar : StarH()
    inner class UsesNestedPlain : Plain()
}

open class TopBase : Handler()

fun shadow() {
    open class TopBase
    val x = object : TopBase() {}
    class L {
        inner class I : TopBase()
    }
}

fun local() {
    open class LocalH : Handler()
    val y = object : LocalH() {}
}

enum class E {
    A {
        inner class InEntry : Handler()
        val z = object : Handler() {}
    };
}

class Varargs {
    inner class V(vararg looper: Looper) : Handler()
    inner class Ctor(l: Looper) : Handler(l) {
        constructor() : this(Looper.getMainLooper())
    }
}

class Accessors {
    val p: Handler
        get() = object : Handler() {}
    init {
        val q = object : Handler() {}
    }
    fun withDefault(h: Handler = object : Handler() {}) {}
}

class Generic<T> {
    inner class G<U> : Handler()
}

class Callback {
    val c = object : Handler({ true }) {}
    val e = object : Handler("x".length.let { Looper.getMainLooper() }) {}
}

typealias HH = Handler

class Aliased {
    inner class A : HH()
    val a = object : HH() {}
}

class Companion {
    companion object {
        val h = object : Handler() {}
    }
    object Named {
        val h = object : Handler() {}
    }
}
