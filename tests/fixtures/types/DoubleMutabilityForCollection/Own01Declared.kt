package own01

import java.util.TreeMap

typealias Names = MutableList<String>

interface Holder {
    var items: MutableList<Int>
}

abstract class Base {
    abstract var map: MutableMap<String, Int>
}

class Impl : Base(), Holder {
    override var items: MutableList<Int> = mutableListOf()
    override var map: MutableMap<String, Int> = mutableMapOf()
    var nullableList: MutableList<Int>? = null
    lateinit var late: MutableSet<String>
    var declaredReadOnly: List<Int> = mutableListOf()
    var collection: MutableCollection<Int> = mutableListOf()
    var aliased: Names = mutableListOf()
    var kotlinArrayList: ArrayList<Int> = ArrayList()
    var kotlinHashMap: kotlin.collections.HashMap<String, Int> = HashMap()
    var javaHashSet: java.util.HashSet<Int> = java.util.HashSet()
    var fullyQualified: kotlin.collections.MutableList<Int> = mutableListOf()
    var treeMap: TreeMap<String, Int> = TreeMap()
    var `back ticked`: MutableList<Int> = mutableListOf()
    var withAccessors: MutableList<Int>
        get() = mutableListOf()
        set(value) {}
    var fn: () -> MutableList<Int> = { mutableListOf() }
    var arr: Array<MutableList<Int>> = arrayOf()
}

class Ctor(var list: MutableList<Int>, val other: MutableList<Int>)

var List<Int>.extension: MutableList<Int>
    get() = toMutableList()
    set(value) {}

fun <T : MutableList<Int>> typeParam(t: T) {
    var x: T = t
    var y = t
}

object Obj {
    var inObject: MutableSet<Int> = mutableSetOf()
    var inferredInObject = hashSetOf(1)
}

class WithCompanion {
    companion object {
        var inCompanion = linkedMapOf("a" to 1)
    }
}
