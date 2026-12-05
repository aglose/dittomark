package c23

fun computeSomething(): Int = 456 * 789

abstract class A {
    open val x: Int = computeSomething()
}
