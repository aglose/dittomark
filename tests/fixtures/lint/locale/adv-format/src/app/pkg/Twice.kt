package app.pkg

import android.util.Log

open class Base(val s: String)

class Prop(val s: String = String.format("%d", 1))

class AllDefault(val a: Int = 1, b: String = String.format("%d", 2)) : Base(String.format("%d", 3)) {
    init {
        String.format("%d", 4)
    }
}

class NotAllDefault(val a: Int, val b: String = String.format("%d", 5)) : Base(String.format("%d", 6)) {
    init {
        String.format("%d", 7)
    }
}

val anon = object : Base(String.format("%d", 8)) {
    init { String.format("%d", 9) }
}

enum class En(val s: String = String.format("%d", 10)) { A, B(String.format("%d", 11)) }

data class Dc(val s: String = String.format("%d", 12))

@JvmInline
value class Vc(val s: String = String.format("%d", 13))

class PrivCtor private constructor(val s: String = String.format("%d", 14))

annotation class Ann(val s: String = "x")

class D2 : Base {
    constructor(x: String = String.format("%d", 15)) : super(String.format("%d", 16))
}

fun logIt() {
    Log.d("t", String.format("%d", 17))
    Log.wtf("t", String.format("%d", 18))
    Log.d("t", "a" + String.format("%d", 19))
    Log.d("t", "${String.format("%d", 20)}")
    Log.d("t", String.format("%d", 21).trim())
    Log.d("t", if (true) String.format("%d", 22) else "")
}
