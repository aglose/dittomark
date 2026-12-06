package test.pkg

import java.util.LinkedHashMap
import java.util.Vector

fun test(lhm: LinkedHashMap<String, String>, vec: Vector<String>) {
    val v = lhm.values
    v.spliterator()
    val k = lhm.keys
    k.stream()
    val e = lhm.entries
    e.parallelStream()
    val it = vec.listIterator()
    it.add("a")
}
