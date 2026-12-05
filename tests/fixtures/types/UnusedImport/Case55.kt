package c55

import t26.x.y.z.Foo

fun <T> id(value: T): T = value

fun test() {
    val value = id("text")
    println(value)
}
