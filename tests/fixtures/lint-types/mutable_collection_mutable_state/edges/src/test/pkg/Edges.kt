package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.setValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.mutableStateOf as msOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.rememberSaveable

class MyList : ArrayList<Int>()
class MyRo(val l: List<Int>) : List<Int> by l
abstract class MyMap : MutableMap<String, Int>
interface Coll : Collection<Int>
interface MColl : MutableCollection<Int>
typealias ML = MutableList<String>
typealias RL = List<String>

fun params(x: MyList, y: MyRo, z: MyMap, c: Coll, m: MColl, t: ML, r: RL, n: MutableList<Int>?, l: List<Int>) {
    mutableStateOf(x)
    mutableStateOf(y)
    mutableStateOf(z)
    mutableStateOf(c)
    mutableStateOf(m)
    mutableStateOf(t)
    mutableStateOf(r)
    mutableStateOf(n)
    mutableStateOf(l)
    mutableStateOf(n!!)
    mutableStateOf(n ?: mutableListOf())
    mutableStateOf(l as MutableList<Int>)
    mutableStateOf(if (l.isEmpty()) mutableListOf(1) else listOf(2))
    mutableStateOf(if (l.isEmpty()) mutableListOf(1) else arrayListOf(2))
    mutableStateOf(l.toMutableList())
}

fun <T : MutableList<Int>> gen(x: T) = mutableStateOf(x)
fun <T> gen2(x: T) = mutableStateOf(x)

fun delegates() {
    val d by mutableStateOf(mutableListOf(1))
    var e: List<Int> by mutableStateOf(mutableListOf(1))
    val g: List<Int> by mutableStateOf(mutableListOf(1))
    e = listOf()
    println(d + e + g)
}

class Holder {
    var items by mutableStateOf(mutableListOf<String>())
    var ro by mutableStateOf(listOf<String>())
    val p get() = mutableStateOf(mutableListOf(1))
    val q: MutableState<MutableMap<Int, Int>> by lazy { mutableStateOf(mutableMapOf()) }
    private val r = msOf(mutableListOf(1))
    private val s = androidx.compose.runtime.mutableStateOf(hashMapOf(1 to 1))
    init {
        mutableStateOf(mutableListOf(1)).value.add(2)
    }
}

fun takesState(s: State<List<Int>>) = s
fun takesMState(s: MutableState<List<Int>>) = s
fun <T> takesAny(s: T) = s

fun args() {
    takesState(mutableStateOf(mutableListOf(1)))
    takesMState(mutableStateOf(mutableListOf(1)))
    takesAny(mutableStateOf(mutableListOf(1)))
    println(mutableStateOf(mutableListOf(1)))
    listOf(1).map { mutableStateOf(mutableListOf(it)) }
    run { mutableStateOf(mutableListOf(1)) }
}

@Composable
fun Screen() {
    val a = remember { mutableStateOf(mutableListOf(1)) }
    val b = remember { mutableStateOf(listOf(1)) }
    var c by remember { mutableStateOf(mutableMapOf<Int, Int>()) }
    val d = rememberSaveable { mutableStateOf(arrayListOf(1)) }
    val e: MutableState<List<Int>> = remember { mutableStateOf(mutableListOf(1)) }
    c = mutableMapOf()
    println(a.value + b.value + c + d.value + e.value)
}

fun local() {
    fun mutableStateOf(x: Any) = x
    mutableStateOf(mutableListOf(1))
}

fun other() {
    test.other.mutableStateOf(mutableListOf(1))
}

fun lambdas(): () -> MutableState<MutableList<Int>> = { mutableStateOf(mutableListOf()) }
val lam = { mutableStateOf(mutableListOf(1)) }

val u1: Any = mutableStateOf(mutableListOf(1))
val u2: Any = mutableStateOf(listOf(1))
fun u3(): Any = mutableStateOf(hashMapOf(1 to 1))
val u4: State<Collection<Int>> = mutableStateOf(mutableListOf(1))
val u5: State<Collection<Int>> = mutableStateOf(listOf(1))
val u6: State<Any>? = mutableStateOf(ArrayList<Int>())
val u7: Any? = mutableStateOf(mutableSetOf(1))
val Int.u8 get() = mutableStateOf(mutableListOf(this))
val u9 get() = mutableStateOf(listOf(1))
val u10: State<List<Int>> get() = mutableStateOf(mutableListOf(1))
val u11: Collection<Int> by mutableStateOf(arrayListOf(1))
val u12: Any by mutableStateOf(listOf(1))
val u13: Any by mutableStateOf(mutableListOf(1))
var u14: Collection<Int> by mutableStateOf(arrayListOf(1))
fun u15(): State<List<Int>> {
    return mutableStateOf(mutableListOf())
}
fun u16(s: State<List<Int>> = mutableStateOf(mutableListOf())) = s
fun u17(s: Any = mutableStateOf(mutableListOf(1))) = s
