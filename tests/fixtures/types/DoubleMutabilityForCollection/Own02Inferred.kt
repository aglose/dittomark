package own02

import java.util.LinkedHashMap

fun factories() {
    var a = arrayListOf(1)
    var b = hashMapOf("a" to 1)
    var c = linkedMapOf("a" to 1)
    var d = hashSetOf(1)
    var e = linkedSetOf(1)
    var f = sortedSetOf(1)
    var g = mutableListOf<Int>()
    var h = listOf(1).toMutableList()
    var i = setOf(1).toMutableSet()
    var j = mapOf(1 to 2).toMutableMap()
    var k = buildList { add(1) }
    var l = mutableListOf(1) as List<Int>
    var m = (mutableListOf(1))
    var n = mutableMapOf<String, Int>().entries
    var o = mutableMapOf<String, Int>().keys
    var p = ArrayList(listOf(1))
    var q = LinkedHashMap<String, Int>()
    var r = java.util.ArrayList<Int>()
    var s = mutableListOf<Int>().also { it.add(1) }
    var t = mutableListOf<Int>().apply { add(1) }
    var u = if (a.isEmpty()) mutableListOf(1) else mutableListOf(2)
    var v = ArrayDeque<Int>()
    var w = mutableListOf(1).asReversed()
    var x = emptyList<Int>().toCollection(ArrayList())
    var y = mutableListOf(1).subList(0, 1)
    var z = arrayOf(1).toMutableList()
}

fun <T> id(t: T): T = t

fun generic() {
    var a = id(mutableListOf(1))
    var b: MutableList<Int>? = null
    var c = b ?: mutableListOf()
    var d = b!!
    var e = b?.toMutableList()
    val f = mutableListOf(1)
    var g = f
}

class Fields {
    val source = mutableListOf(1)
    var copy = source
    var lazyList = run { mutableListOf(1) }
    fun make(): MutableList<Int> = mutableListOf()
    fun makeInferred() = hashMapOf(1 to 2)
    var fromFun = make()
    var fromInferredFun = makeInferred()
    var fromThis = this.make()
}

fun javaResults() {
    var a = java.util.HashMap.newHashMap<String, Int>(3)
    var b = java.util.LinkedHashMap.newLinkedHashMap<String, Int>(3)
    var c = java.util.HashSet.newHashSet<Int>(3)
    var d = java.util.Collections.synchronizedList(mutableListOf(1))
    var e = System.getenv()
    var f: java.util.HashMap<String, Int> = java.util.HashMap.newHashMap(3)
}

@Suppress("DoubleMutability")
var suppressedByAlias = mutableListOf(1)

@Suppress("DoubleMutabilityForCollection")
var suppressedById = mutableListOf(1)

fun destructuring() {
    var (a, b) = mutableListOf(1) to mutableListOf(2)
    for (x in listOf(mutableListOf(1))) {}
    listOf(1).forEach { var inLambda = mutableListOf(it) }
}
