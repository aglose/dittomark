package nulltostr

class Custom {
    override fun toString(): String = "Custom"
}

class Outer {
    override fun toString(): String = "Outer"
    fun inside(s: String?) = with(s) { toString() }
}

fun cases(s: String?, nonNull: String, custom: Custom?) {
    s.toString()
    custom.toString()
    nonNull.toString()
    s?.toString()
    "$s"
    "${s}"
    "${(s)}"
    "${s?.length}"
    "${s?.toString()}"
    "${nonNull?.length}"
    "$nonNull"
    "${s == null}"
    with(s) { toString() }
    with(nonNull) { toString() }
    if (s != null) {
        s.toString()
        "$s"
    }
    val j = System.getProperty("k")
    j.toString()
    "$j"
}
