package cases

fun f1() {
    var i = 0
    i = i-- // invalid
    i = 1 + i++ // invalid
    i = i++ + 1 // invalid
}

fun f2() {
    var i = 0
    var j = 0
    j = i++
}

fun f3(): Int {
    var i = 0
    var j = 0
    if (i == 0) return 1 + j++
    return i++
}

fun f4(): String {
    var id = 0
    return id++.toString()
}

class Test1 {
    private var runningId: Long = 0

    fun increment() {
        runningId++
    }

    fun getId(): Long {
        return runningId++
    }
    fun getIdString(): String {
        return runningId++.toString()
    }
}

class Foo1(var i: Int = 0) {
    fun getIdAndIncrement(): Int {
        return i++
    }
}

class Test2 {
    private var runningId: Long = 0

    fun getId(): Long {
        var runningId: Long = 0
        return runningId++
    }
}

class Foo2(var i: Int = 0) {
    fun foo(): Int {
        var i = 0
        return i++
    }
}

val str: String? = ""

fun f5(): String {
    return str!!
}

fun f6(): Int {
    return str!!.count()
}

fun f7() {
    val str: String? = ""
    str!!
}
