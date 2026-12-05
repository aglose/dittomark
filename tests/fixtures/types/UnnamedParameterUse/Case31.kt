package c31

interface Behaviour

class B(i: Int) : Behaviour

class A(i: Int, j: Int): Behaviour by B(i)

fun test() {
    A(1, 2)
}
