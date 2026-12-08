package test.pkg

import androidx.compose.runtime.MutableState
import androidx.compose.runtime.State
import androidx.compose.runtime.mutableStateListOf
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.structuralEqualityPolicy
import java.util.HashMap
import java.util.LinkedList

val a1 = mutableStateOf(mutableListOf(1))
val a2 = mutableStateOf(listOf(1))
val a3 = mutableStateOf(mutableMapOf(1 to 2))
val a4 = mutableStateOf(mapOf(1 to 2))
val a5 = mutableStateOf(mutableSetOf(1))
val a6 = mutableStateOf(setOf(1))
val a7 = mutableStateOf(ArrayList<Int>())
val a8 = mutableStateOf(HashMap<Int, Int>())
val a9 = mutableStateOf(LinkedList<Int>())
val a10 = mutableStateOf(arrayListOf(1))
val a11 = mutableStateOf(hashSetOf(1))
val a12 = mutableStateOf(emptyList<Int>())
val a13 = mutableStateOf<List<Int>>(mutableListOf(1))
val a14: MutableState<List<Int>> = mutableStateOf(mutableListOf(1))
val a15: MutableState<MutableList<Int>> = mutableStateOf(mutableListOf(1))
val a16: State<List<Int>> = mutableStateOf(mutableListOf(1))
val a17 = mutableStateOf<MutableList<Int>?>(null)
val a18 = mutableStateOf(null)
val a19 = mutableStateOf(mutableListOf(1), structuralEqualityPolicy())
val a20 = androidx.compose.runtime.mutableStateOf(mutableListOf(1))
val a22 = mutableStateOf(1)
val a23 = mutableStateOf("s")
val a24 = mutableStateOf(arrayOf(1))
val a25 = mutableStateOf(IntArray(1))
val a26 = mutableStateOf(mutableStateListOf<Int>())
val a27 = mutableStateOf(mutableStateMapOf<Int, Int>())
val a28 = mutableStateOf(sequenceOf(1))
val a29 = mutableStateOf(mutableListOf(1) as List<Int>)
val a30 = mutableStateOf(java.util.Collections.emptyList<Int>())
val a31 = mutableStateOf(StringBuilder())
val a32 = mutableStateOf(java.util.ArrayDeque<Int>())
val a33 = mutableStateOf(mutableListOf(1).iterator())
val a34 = mutableStateOf(androidx.collection.mutableIntListOf())
val a35 = mutableStateOf(value = mutableListOf(1))
val a36 = mutableStateOf<Collection<Int>>(mutableListOf(1))
val a37 = mutableStateOf<MutableCollection<Int>>(mutableListOf(1))
val a38 = mutableStateOf<Map<Int, Int>>(HashMap())
val a39 = mutableStateOf<Iterable<Int>>(mutableListOf(1))
val a40 = mutableStateOf<Any>(mutableListOf(1))
val a41 = mutableStateOf(mutableListOf(1)).value
val a42 = mutableStateOf(java.util.concurrent.ConcurrentHashMap<String, Int>())
val a43 = mutableStateOf(mutableListOf(1).toList())
val a44 = mutableStateOf(mutableListOf(1).toMutableList())
val a45 = mutableStateOf(emptyMap<Int, Int>().toMutableMap())

fun f1() = mutableStateOf(mutableListOf<Int>())
fun f2(): MutableState<List<Int>> = mutableStateOf(mutableListOf())
fun f3(): State<List<Int>> = mutableStateOf(mutableListOf())
fun f4() {
    mutableStateOf(mutableListOf(1))
    val x = mutableStateOf(mutableSetOf(1))
    val y: MutableState<Set<Int>> = mutableStateOf(mutableSetOf(1))
    println(x to y)
}
fun f5(): MutableState<MutableList<Int>> {
    return mutableStateOf(mutableListOf())
}

@Suppress("MutableCollectionMutableState")
val sup = mutableStateOf(mutableListOf(1))
