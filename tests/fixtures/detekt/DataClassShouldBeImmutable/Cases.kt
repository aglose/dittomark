// Cases from detekt's DataClassShouldBeImmutableSpec.

// --- case 1
data class C(val i: Int) {
    var s: String? = null
}

// --- case 2
data class C(val i: Int) {
    var s: String = ""
        private set
}

// --- case 3
data class C(val i: Int) {
    lateinit var s: String
}

// --- case 4
data class C(val i: Int) {
    val s: String? = null
}

// --- case 5
data class C(val i: Int) {
    val s: String by lazy { "" }
}

// --- case 6
class C(var i: Int) {
    val s: String by lazy { "" }
}
