package own02

fun one(a: Int, b: Int, c: Int, d: Int) = a + b + c + d

class Two(val a: Int, val b: String, val c: Int, val d: Int) {
    constructor(a: Int, b: Int, c: Int, d: Int) : this(a, "", c, d)
}

fun test(x: Int) {
    one(Undefined.x, 2, 3, 4)
    one(undefined(), 2, 3, 4)
    Two(1, Undefined.y, 3, 4)
    Two(1, 2, 3, 4)
    Two(1, "", 3, 4)
    Two(Undefined.z, 2, 3, 4)
}
