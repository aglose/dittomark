package cases

import kotlinx.coroutines.GlobalScope as GS
import java.lang.Integer as Int2

class Foo {
    fun bar() {}
    fun baz(): Foo = this
    var x = 1
}

// --- UnnecessaryTemporaryInstantiation ---
fun temp2(): String {
    val a = Int2(1).toString()
    val b = Integer(1).toString().also { println(it) }
    val c = Integer(1).toString() + ""
    val d = "" + Integer(1).toString()
    val e = Integer.valueOf(1).toString()
    val f = Integer(1).toString().let { Integer(2).toString() }
    val g = Boolean(true)
        .toString()
    val h = Integer(1).toString()?.length
    val i = Integer(1)
    val j = if (true) Integer(1).toString() else Long(1).toString()
    val k = Integer(1).toString(); val l = Integer(1).toString()
    val m = this.Integer(1).toString()
    val n = Integer(1).toString().toString()
    val o = Integer()
        toString()
    val p = (Integer(1).toString())
    val q = arrayOf(Integer(1).toString())
    val r = Integer(1).toString() to Double(1.0).toString()
    val s = Integer(1).toString() as Any
    val t = !Boolean(true).toString().isEmpty()
    val u = Integer(1) to toString()
    val v = Integer(1)..toString()
    val w = Integer(1)in toString()
    val y = Integer(1)==toString()
    val z = Integer(1)==
        toString()
    return Integer(1).toString()
}
