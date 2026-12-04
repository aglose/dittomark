package cases

val i = Integer(1).toString()
val j = Integer.toString(1)

val b1 = Boolean(true).toString()
val b2 = Byte(1).toString()
val b3 = Short(1).toString()
val b4 = Long(1).toString()
val b5 = Float(1f).toString()
val b6 = Double(1.0).toString()
val b7 = Character('a').toString()
val b8 = String("a").toString()
val b9 = Int(1).toString()

val q1 = java.lang.Integer(1).toString()
val q2 = Integer(1)?.toString()
val q3 = Integer(1) .toString()
val q4 = Integer(1). toString()
val q5 = Integer(1)
    .toString()
val q6 = Integer(1).toString( )
val q7 = Integer(1).toString ()
val q8 = Integer(1).toString().length
val q9 = Integer(1).toString(2)
val q10 = Integer(1).hashCode()
val q11 = Integer(1)!!.toString()
val q12 = (Integer(1)).toString()
val q13 = Integer(1).toString() + Integer(2).toString()
val q14 = Integer(1)/* c */.toString()
val q15 = Integer(1)./* c */toString()
val q16 = Integer(1).toString
val q17 = Integer<Int>(1).toString()
val q18 = Integer(1) { }.toString()
val q19 = Integer { 1 }.toString()
val q20 = `Integer`(1).toString()
val q21 = Integer(1).`toString`()
val q22 = Integer(1)+toString()
val q23 = Integer(1) + toString()
val q24 = Integer(1)?:toString()
val q25 = Integer(1)::toString

// Never looked at: detekt does not descend into a call.
val n1 = println(Integer(1).toString())
val n2 = listOf(1).map { Integer(it).toString() }
val n3 = listOf(Integer(1).toString())
val n4 = run { Integer(1).toString() }
val n5 = "a".plus(Integer(1).toString())
val n6 = Integer(Integer(1).toString().length).toString()
val n7 = Integer(1).toString().plus(Integer(2).toString())

// Not inside a call: string templates, conditions, bodies.
val t1 = "${Integer(1).toString()}"
val t2 = if (Integer(1).toString() == "1") Long(2).toString() else Double(2.0).toString()
val t3 = when (Float(1f).toString()) {
    Short(1).toString() -> Byte(1).toString()
    else -> ""
}
val t4 = arrayOf(1)[Integer(0).toString().length]
val t5 = object {
    val x = Integer(1).toString()
    fun f() = Integer(1).toString()
}
val t6 = { Integer(1).toString() }
val t7 = fun() = Integer(1).toString()

@Suppress(Integer(1).toString())
fun statements(): String {
    Integer(1)
    toString()
    Integer(1);toString()
    Integer(1); toString()
    Integer(1) // comment
    toString()
    Integer(1)

    toString()
    Integer(1);
    toString()
    val a = Integer(1)
    toString()
    if (true) Integer(1)
    toString()
    for (x in listOf(1)) {
        Integer(x)
        toString()
    }
    try {
        Integer(1).toString()
    } catch (e: Exception) {
        Integer(2).toString()
    } finally {
        Integer(3).toString()
    }
    return Integer(1).toString()
}

class C(val s: String = Integer(1).toString()) : Base(Integer(1).toString()) {
    constructor() : this(Integer(1).toString())

    val p: String
        get() = Integer(1).toString()

    val d by lazy { Integer(1).toString() }

    init {
        Integer(1)
        toString()
    }

    companion object {
        const val K = 1
        val v = [Integer(1),toString()]
    }
}

open class Base(val t: String)
