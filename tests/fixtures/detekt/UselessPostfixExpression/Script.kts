// c
lateinit var a: String

/** d */
lateinit var b: String

@Ann
lateinit var c: String

class K {
    // e
    lateinit var d: String
    override fun equals(other: Any?) = true
    fun equals(x: Int) = false
}

fun equals(x: Int) = true

fun f() {
    // g
    lateinit var e: String
    for (i in 1..2) { break }
    var i = 0
    i = i++
}

var j = 0
j = j++
for (k in 5..1) { return }
while (true) { break }
System.gc()
run { System.gc() }
if (true) lateinit var z: String
