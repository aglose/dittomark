// Cases from detekt's EqualsNullCallSpec.

// --- case 1
fun x(a: String) {
    a.equals(null)
}

// --- case 2
fun x(a: String, b: String) {
    a.equals(b.equals(null))
}

// --- case 3
fun x(a: String, b: String) {
    a.equals(b)
}
