package cases

fun adv(): Any {
    val a = Integer(1).toString()
    val b = Integer(1)?.toString()
    val c = Integer(1)!!.toString()
    val d = Integer(1)
        .toString()
    val e = Integer(1)/* c */.toString()
    val f = Integer(1)./* c */toString()
    val g = Integer(1).toString().length
    val h = Integer(1).toString() + Long(2).toString()
    val i = `Integer`(1).toString()
    val j = Integer<Int>(1).toString()
    val k = Integer(1).toString ()
    val l = Integer(1).toString( )
    val m = Integer(1) { }.toString()
    val n = (Integer(1)).toString()
    val o = Integer(1)..toString()
    val p = Integer(1) in toString()
    val q = Integer(1)?:toString()
    val r = Integer(1)::toString
    val s = Integer(1).also { }.toString()
    val t = listOf(Integer(1)).toString()
    val u = "${Integer(1).toString()}"
    val v = if (true) Integer(1).toString() else ""
    val w = { Integer(1).toString() }
    val x = Byte(1).toString(); val y = Short(1).toString()
    val z = Integer(1)
    toString()
    Integer(1);toString()
    Integer(1) ; toString()
    Integer(1)
    // comment
    toString()
    return Integer(1).toString()
}

class InClass {
    val p = Integer(1).toString()
    val g get() = Double(1.0).toString()
    init { Float(1f).toString() }
    fun f(s: String = Boolean(true).toString()) = s
    companion object {
        val o = object { val q = Long(1).toString() }
    }
}

enum class En(val s: String) {
    A(Integer(1).toString());
}

@Target(AnnotationTarget.CLASS)
annotation class Ann(val s: String)

@Ann(Integer(1).toString())
class Annotated : Base(Integer(1).toString()) {
    constructor(i: Int) : this(Integer(i).toString())
    constructor(s: String) : super(Integer(1).toString())
}

open class Base(val s: String)

fun more(a: Array<Any>) {
    a[Integer(1),toString()]
    a[Integer(1), toString()]
    a[Integer(1) ,toString()]
    @Suppress("UnnecessaryTemporaryInstantiation")
    val b = Integer(1).toString()
    val c = @Suppress("UnnecessaryTemporaryInstantiation") Integer(1).toString()
    val é = "😀"; val d = Integer(1).toString()
}
