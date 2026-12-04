package app.pkg

open class Base(val s: String)

class Prop(val s: String = "a".toUpperCase())

class AllDefault(val a: Int = 1) : Base("b".toLowerCase()) {
    init {
        "c".capitalize()
    }
}

val anon = object : Base("d".decapitalize()) {}

fun f() {
    "e".`toUpperCase`()
    "f" .toUpperCase ()
    "g"
        .toLowerCase()
    ("h" + "i").toUpperCase()
    "j".toUpperCase().toLowerCase()
    "${"k"}".capitalize()
    "l".toUpperCase(java.util.Locale.ROOT)
    "m".toUpperCase(*arrayOf())
    ("n" as java.lang.String).toUpperCase()
    'q'.uppercaseChar()
    "r".toUpperCase().let { "s".toLowerCase() }
    listOf("t".toUpperCase())
}
