package test.pkg

import java.util.ArrayList
import java.util.HashMap
import java.util.LinkedHashMap
import java.util.Vector

fun test(lhm: LinkedHashMap<String, String>, hm: HashMap<String, String>, vec: Vector<String>, al: ArrayList<String>) {
    val v = lhm.values
    v.spliterator()
    val k = lhm.keys
    k.stream()
    val e = lhm.entries
    e.parallelStream()
    val ch = v.spliterator().characteristics()
    val hv = hm.values
    hv.spliterator()
    val it = vec.listIterator()
    it.add("a")
    val ait = al.listIterator()
    ait.add("b")
}
