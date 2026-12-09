package test.pkg

import androidx.compose.runtime.Composable
import androidx.compose.runtime.MutableState
import androidx.compose.runtime.SnapshotMutationPolicy
import androidx.compose.runtime.State
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.referentialEqualityPolicy
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue

val q1 by mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
val q2: List<Int> by mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
val q3: Any = mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
val q4: State<List<Int>> = mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
val q5 get() = mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
fun q6(pol: SnapshotMutationPolicy<Collection<Int>>): Any = mutableStateOf(arrayListOf(1), pol)
fun q7() = mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>()).also { println(it) }

@Composable
fun Q8(pol: SnapshotMutationPolicy<List<Int>>) {
    val a = remember { mutableStateOf(mutableListOf(1), pol) }
    val b by remember { mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>()) }
    val c: List<Int> by remember { mutableStateOf(mutableListOf(1)) }
    val d: Any = remember { mutableStateOf(mutableListOf(1)) }
    val e = remember { mutableStateOf(mutableListOf(1), policy = pol) }
    println(a.value + b + c + d)
    println(e)
}

class Q9 {
    val p: Any
        get() = mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
    val r: State<List<Int>>
        get() {
            return mutableStateOf(mutableListOf(1))
        }
    val s get() = (mutableStateOf(hashSetOf(1)))
    var t: MutableList<Int> by mutableStateOf(mutableListOf(1))
    val u: MutableList<Int> by mutableStateOf(mutableListOf())
    val v: List<Int> by mutableStateOf(mutableListOf<Int>() as List<Int>)
}

fun <S> takeS(s: State<S>) = s
fun <S> both(a: State<S>, b: State<S>) = a to b
fun q10() {
    takeS(mutableStateOf(mutableListOf(1)))
    takeS<List<Int>>(mutableStateOf(mutableListOf(1)))
    both(mutableStateOf(mutableListOf(1)), mutableStateOf(listOf(1)))
}

fun q11(c: Boolean): Any = if (c) mutableStateOf(mutableListOf(1)) else 1
fun q12(c: Boolean): State<List<Int>> = when {
    c -> mutableStateOf(mutableListOf(1))
    else -> mutableStateOf(listOf(1))
}
fun q13(): Any {
    return mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())
}
val q14: State<List<Int>> = mutableStateOf(value = mutableListOf(1), policy = referentialEqualityPolicy())
val q15: Any = mutableStateOf(value = mutableListOf(1), policy = referentialEqualityPolicy())
fun q16(x: MutableList<out Number>) = mutableStateOf(x)
fun q17(x: Map<Int, Int>) = mutableStateOf(x as MutableMap)
val q18 = mutableStateOf<MutableList<Int>>(mutableListOf()).value
val q19: () -> Any = { mutableStateOf(mutableListOf(1)) }
val q20 = mutableStateOf(mutableListOf(1)) as State<List<Int>>
val q21 = mutableStateOf(mutableListOf(1))!!
val q22 = mutableStateOf(mutableListOf(1))?.value
val q23: MutableState<List<Int>> = mutableStateOf(mutableListOf(1)).apply { }
val q24 = mutableStateOf(mutableListOf(1)) as MutableState<List<Int>>
val q25: MutableState<List<Int>> = mutableStateOf(mutableListOf(1))!!
val q26 = (mutableStateOf(mutableListOf(1)))!!
val q27 = mutableStateOf(mutableListOf(1)) as? State<List<Int>>
val q28: Any = mutableStateOf(mutableListOf(1))!!
val q29: State<List<Int>> = (mutableStateOf(mutableListOf(1)))!!
val q30 = mutableStateOf(mutableListOf()) as MutableState<MutableList<Int>>
val q31 = mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>())!!

@Composable
fun Q32() {
    val a: MutableState<List<Int>> = remember { mutableStateOf(mutableListOf(1)) }
    val b: Any = remember { mutableStateOf(mutableListOf(1)) }!!
    val c: State<List<Int>> = remember { (mutableStateOf(mutableListOf(1))) }
    var d: List<Int> by remember { mutableStateOf(mutableListOf(1)) }
    val e: MutableList<Int> by remember { mutableStateOf(mutableListOf(1)) }
    val g: List<Int> by remember { mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>()) }
    val h: Any = remember { mutableStateOf(mutableListOf(1), referentialEqualityPolicy<List<Int>>()) }
    val i: State<List<Int>> = remember<MutableState<List<Int>>> { mutableStateOf(mutableListOf(1)) }
    val j: Any = remember { println(); mutableStateOf(mutableListOf(1)) }
    val k: Any = remember { mutableStateOf(mutableListOf(1)) }.value
    d = listOf()
    println(a to b to c to d to e to g to h to i to j to k)
}

val pol1 = object : SnapshotMutationPolicy<List<Int>> {
    override fun equivalent(a: List<Int>, b: List<Int>) = a == b
}
fun pols(c: Boolean, ps: List<SnapshotMutationPolicy<List<Int>>>, m: Map<Int, SnapshotMutationPolicy<List<Int>>>) {
    mutableStateOf(mutableListOf(1), if (c) referentialEqualityPolicy<List<Int>>() else structuralEqualityPolicy())
    mutableStateOf(mutableListOf(1), ps[0])
    mutableStateOf(mutableListOf(1), m[0]!!)
    mutableStateOf(mutableListOf(1), pol1)
    mutableStateOf(mutableListOf(1), object : SnapshotMutationPolicy<List<Int>> {
        override fun equivalent(a: List<Int>, b: List<Int>) = a == b
    })
    mutableStateOf(mutableListOf(1), ps.first())
    mutableStateOf(mutableListOf(1), run { referentialEqualityPolicy<List<Int>>() })
    mutableStateOf(mutableListOf(1), ps.firstOrNull() ?: referentialEqualityPolicy())
    mutableStateOf(mutableListOf(1), (ps as List<SnapshotMutationPolicy<List<Int>>>)[0])
    mutableStateOf(mutableListOf(1), myPolicy())
    mutableStateOf(mutableListOf(1), unresolvedPolicy())
}
fun <X> myPolicy(): SnapshotMutationPolicy<X> = structuralEqualityPolicy()
