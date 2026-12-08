package test.pkg

import com.google.errorprone.annotations.CompileTimeConstant

private val privTop = "pt"
private var privTopVar = "pv"
lateinit var late: String

class Logger(@CompileTimeConstant val tag: String, val other: String) {
    fun log(@CompileTimeConstant msg: String) {}
    fun String.ext(@CompileTimeConstant m: String) {}

    private val privMember = "pm"
    val member = "m"
    val getterOnly: String get() = "g"

    companion object {
        val companionVal = "cv"
        const val COMPANION_CONST = "cc"
    }

    fun use(param: String, list: List<String>, arr: Array<String>) {
        log(tag)
        log(other)
        log(this.other)
        log(privMember)
        log(member)
        log(this.member)
        log(getterOnly)
        log(companionVal)
        log(COMPANION_CONST)
        log(privTop)
        log(privTopVar)
        log(late)
        "x".ext(param)
        "x".ext("ok")
        list.forEach { log(it) }
        list.forEach { s -> log(s) }
        for (s in list) log(s)
        val f = { p: String -> log(p) }
        fun inner(q: String) { log(q) }
        fun innerOk() { log(param) }
        Logger("t", param)
        Logger(param, "o")
        Logger(tag = param, other = "o")
        log(arr[0])
        log(list.first())
        log(param!!)
        log(param as String)
        log(param ?: "z")
        log(if (param.isEmpty()) "a" else { "b" })
        log(if (param.isEmpty()) "a" else { param })
        log("$param")
        log("${param}x")
        log("${"a"}b")
        log("a" + 1)
        log(1.toString())
        log(true.toString())
        log(param.plus("a"))
        log(param.length.toString())
        log(Logger::class.java.name)
        log("x".repeat(2))
        log(setOf("a").toString())
    }
}

fun ints(@CompileTimeConstant n: Int, @CompileTimeConstant b: Boolean, @CompileTimeConstant c: Char, @CompileTimeConstant l: Long) {}
fun nullable(@CompileTimeConstant s: String?) {}

fun more(x: Int, flag: Boolean, ch: Char) {
    ints(x, flag, ch, 1L)
    ints(1, true, 'c', x.toLong())
    ints(1 shl 2, !true, 'c', 2L * 3)
    ints(x shl 2, !flag, 'c', 2L * x)
    ints(+x, -x, 'c', 1)
    nullable(null)
    var counter = 0
    counter++
    ints(counter, false, 'a', 0L)
}
