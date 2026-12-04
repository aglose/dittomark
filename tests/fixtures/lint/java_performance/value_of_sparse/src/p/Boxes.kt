package p

import android.util.SparseArray
import android.util.SparseArray as SA
import java.lang.Double as JDouble
import java.lang.Float
import java.lang.Byte as JByte

class Boxes {
    fun valueOf(x: Int, s: String) {
        val a = Integer(x)
        val b = Integer(s)
        val c = Integer((42))
        val d = Character('x')
        val e = java.lang.Long(1L)
        val f = JDouble(1.0)
        val g = Float(1f)
        val h = JByte(1.toByte())
        val i = java.lang.Short(1.toShort())
        val j = java.lang.Integer(/* answer */ 42)
        val k = Integer.valueOf(1)
        val l = java.lang.Boolean(
            s == "x"
                && x > 0
        )
        val m = java.lang.String("x")
    }

    fun sparse() {
        val a = SparseArray<Int>()
        val b = SparseArray<Int?>(10)
        val c = SparseArray<Boolean>()
        val d = SparseArray<Boolean?>()
        val e = SA<kotlin.Int>()
        val f = android.util.SparseArray<java.lang.Integer>()
        val g = SparseArray<String>()
        val h = SparseArray<Long>()
        val i: SparseArray<Int> = SparseArray()
        val j = SparseArray<List<Int>>()
        val k = java.util.HashMap<Int, Int>()
    }
}
