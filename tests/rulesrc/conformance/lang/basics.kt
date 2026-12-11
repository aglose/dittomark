// Literals, arithmetic (32-bit wrapping Int, Long, Double), Char arithmetic, comparisons,
// short-circuit logic, string templates and concatenation, compound assignment, ++ / --.
// The IR of `main` is built by hand in src/rulesrc/eval_conformance.rs (`basics`).

fun main() {
    val a = 7
    val b = -3
    println(a + b)
    println(a - b)
    println(a * b)
    println(a / b)
    println(a % b)
    println(b % a)
    println(2147483647 + 1)
    println(2147483647 * 2)
    println(-2147483647 - 1)
    println(10L * 1000000000)
    println(7 / 2.0)
    println(1.0 / 3)
    println(1e7)
    println(1.0e-4)
    println(0.001)
    println(100.0)
    println(-0.0)
    println(0.0 / 0.0)
    println(1.0 / 0.0)
    println(123456789.125)
    println(0.1 + 0.2)
    println('a' + 1)
    println('z' - 'a')
    println('c' - 1)
    println(3 < 5 && 5 <= 5)
    println("abc" < "abd")
    println(!(1 > 2))
    println(-a)
    var calls = 0
    fun side(v: Boolean): Boolean {
        calls++
        return v
    }
    println(side(false) && side(true))
    println(side(true) || side(false))
    println(calls)
    val s: String? = null
    println("x=$a, y=${a * 2}, s=$s, c=${'q'}, u=${Unit}, t=${true}")
    println("a" + 1 + 2)
    println(s + "!")
    var i = 5
    println(i++)
    println(++i)
    i += 10
    println(i)
    i -= 2
    i *= 3
    i /= 4
    i %= 5
    println(i)
    var d = 1.5
    d += 1
    println(d)
    var c = 'a'
    c++
    println(c)
    println(1..5)
    println(5 in 1..10)
    println(10 !in 1..<10)
    println(1 until 1)
    println(3L > 2)
}
