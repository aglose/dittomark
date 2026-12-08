package test.pkg

import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.neverEqualPolicy
import androidx.compose.runtime.referentialEqualityPolicy
import androidx.compose.runtime.structuralEqualityPolicy
import androidx.compose.runtime.SnapshotMutationPolicy
import androidx.compose.runtime.remember
import androidx.compose.runtime.Composable
import android.annotation.SuppressLint

val p1 = mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
val p2 = mutableStateOf(mutableListOf(1), neverEqualPolicy())
val p3 = mutableStateOf(policy = structuralEqualityPolicy(), value = mutableListOf(1))
val p4 = mutableStateOf(policy = structuralEqualityPolicy<List<Int>>(), value = mutableListOf(1))
fun p5(pol: SnapshotMutationPolicy<Collection<Int>>) = mutableStateOf(mutableListOf(1), pol)
fun p6(pol: SnapshotMutationPolicy<MutableList<Int>>) = mutableStateOf(mutableListOf(1), pol)
fun p7() {
    mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
    mutableStateOf(arrayListOf(1), structuralEqualityPolicy<Collection<Int>>())
}

fun w1(c: Boolean, n: MutableList<Int>?) {
    mutableStateOf(when { c -> mutableListOf(1); else -> listOf(1) })
    mutableStateOf(when { c -> mutableListOf(1); else -> arrayListOf(1) })
    mutableStateOf(try { mutableListOf(1) } catch (e: Exception) { listOf(1) })
    mutableStateOf(try { mutableListOf(1) } catch (e: Exception) { arrayListOf(1) })
    mutableStateOf(n ?: listOf())
    mutableStateOf(n ?: emptyList())
    mutableStateOf(listOf(1) as? MutableList<Int>)
    mutableStateOf(mutableListOf(1) as MutableIterable<Int>)
    mutableStateOf(ArrayDeque<Int>())
    mutableStateOf(buildList { add(1) })
    mutableStateOf(java.util.Collections.unmodifiableList(listOf(1)))
    mutableStateOf(mutableListOf(1).asReversed())
    mutableStateOf(mutableListOf(1).subList(0, 0))
    mutableStateOf(mutableMapOf(1 to 1).entries)
    mutableStateOf(mutableMapOf(1 to 1).keys)
    mutableStateOf(mapOf(1 to 1).keys)
    mutableStateOf(java.util.BitSet())
    mutableStateOf(java.util.PriorityQueue<Int>())
    mutableStateOf(java.util.TreeMap<Int, Int>())
    mutableStateOf(java.util.Properties())
}

fun s1(x: Any, y: List<Int>) {
    if (x is MutableList<*>) mutableStateOf(x)
    if (y is MutableList<Int>) mutableStateOf(y)
    if (y is ArrayList<Int>) mutableStateOf(y)
}

fun e1(c: Boolean, st: MutableState<List<Int>>?) {
    val a = if (c) mutableStateOf(mutableListOf(1)) else mutableStateOf(listOf(1))
    val b = st ?: mutableStateOf(mutableListOf(1))
    val d = if (c) mutableStateOf(mutableListOf(1)) else null
    println(a to b to d)
}

var as1: State<List<Int>> = mutableStateOf(listOf())
var as2: MutableState<List<Int>> = mutableStateOf(listOf())
fun as3() {
    as1 = mutableStateOf(mutableListOf(1))
    as2 = mutableStateOf(mutableListOf(1))
}

val t1: MutableState<out List<Int>> = mutableStateOf(mutableListOf(1))
val t2: State<*> = mutableStateOf(mutableListOf(1))
val t3: MutableState<*> = mutableStateOf(mutableListOf(1))
val t4: MutableState<in MutableList<Int>> = mutableStateOf(mutableListOf(1))
val t5: State<out Any> = mutableStateOf(mutableListOf(1))
val t6 = listOf<State<List<Int>>>(mutableStateOf(mutableListOf(1)))
val t7: State<List<Int>>? = null ?: mutableStateOf(mutableListOf(1))
val t8: java.io.Serializable = mutableStateOf(mutableListOf(1))
val t9: State<List<Int>> = (mutableStateOf(mutableListOf(1)))

fun lam1() {
    val f = fun() = mutableStateOf(mutableListOf(1))
    val g = fun(): State<List<Int>> = mutableStateOf(mutableListOf(1))
    val h = fun(): MutableState<List<Int>> { return mutableStateOf(mutableListOf(1)) }
    println(f to g to h)
}

inline fun inl(block: () -> Unit) = block()
fun lam2() {
    inl { mutableStateOf(mutableListOf(1)) }
    inl {
        mutableStateOf(mutableListOf(1))
        println()
    }
    listOf(1).forEach { mutableStateOf(mutableListOf(it)) }
}

class Shadow {
    fun mutableStateOf(v: Any) = v
    val x = mutableStateOf(mutableListOf(1))
}

object Obj {
    fun <T> mutableStateOf(value: T) = listOf(value)
    val y = mutableStateOf(mutableListOf(1))
}

fun MutableList<Int>.ext() = mutableStateOf(this)
fun List<Int>.ext2() = mutableStateOf(this)
fun <T : List<Int>> bnd(x: T) = mutableStateOf(x)
fun <T> nul(x: T?) = mutableStateOf(x)

@SuppressLint("MutableCollectionMutableState")
val sup1 = mutableStateOf(mutableListOf(1))
@Suppress("all")
val sup2 = mutableStateOf(mutableListOf(1))
fun sup3() {
    @Suppress("MutableCollectionMutableState")
    val z = mutableStateOf(mutableListOf(1))
    println(z)
}

@Composable
fun Comp() {
    val a = remember { mutableStateOf(mutableListOf(1)) }
    val b: State<List<Int>> = remember { mutableStateOf(mutableListOf(1)) }
    val c = remember<MutableState<List<Int>>> { mutableStateOf(mutableListOf(1)) }
    val d = remember(1) { mutableStateOf(mutableListOf(1)) }
    var e by remember { mutableStateOf(mutableListOf(1)) }
    val g by remember { mutableStateOf(java.util.ArrayList<Int>()) }
    e = mutableListOf()
    println(a.value + b.value + c.value + d.value + e + g)
}

class Gen<T>(val v: T) {
    val s = mutableStateOf(v)
}
fun gen() = Gen(mutableListOf(1)).s

val unres = mutableStateOf(Unresolved())
val unres2 = mutableStateOf(com.missing.Lib.list())
