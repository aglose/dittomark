@file:Suppress("unused")

package test.pkg

annotation class A

annotation class B(val x: Int)

@A
@B(1)
fun annotatedFun() {}

enum class Color {
    RED,
    GREEN,
    BLUE,
}
