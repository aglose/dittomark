package propbefore

class Sample(val ctorParam: Int) {
    val first = second
    val viaHelper = helper1()
    private fun helper1() = helper2()
    private fun helper2() = third
    init {
        println(fourth)
        val ok = ctorParam
    }
    fun methodBefore() = fifth
    fun otherInstance(o: Sample) = o.sixth
    val second = 2
    val third = 3
    val fourth = 4
    val fifth = 5
    val sixth = 6
    val okAfter = second

    fun shadowTest(seventh: Int) = seventh
    fun localShadow() {
        val seventh = 0
        println(seventh)
    }
    val seventh = 7

    class Nested {
        val a = b
        val b = 1
    }
}

fun localsAndAnon() {
    val anon = object {
        val a = b
        val b = 1
    }
    class Local {
        val a = b
        val b = 1
    }
}
