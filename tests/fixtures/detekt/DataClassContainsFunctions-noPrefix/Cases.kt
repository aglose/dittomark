// Cases from detekt's DataClassContainsFunctionsSpec.

// --- case 1
data class C(val s: String) {
    fun f() {}

    data class Nested(val i: Int) {
        fun toConversion() = C(i.toString())
    }
}

// --- case 2
data class Vector2(val x: Float, val y: Float) {
    operator fun plus(other: Vector2): Vector2 = Vector2(x + other.x, y + other.y)
}

// --- case 3
class C {
    fun f() {}
}

// --- case 4
data class C(val i: Int) {

    override fun hashCode(): Int {
        return super.hashCode()
    }

    override fun equals(other: Any?): Boolean {
        return super.equals(other)
    }

    override fun toString(): String {
        return super.toString()
    }
}
data class C0(val i: Int)
