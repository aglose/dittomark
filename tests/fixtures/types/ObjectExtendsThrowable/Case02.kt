package c2

sealed class DomainException : RuntimeException() {
    data class Exception1(val prop1: String, val prop2: Boolean) : DomainException()
    class Exception2 : DomainException()
    object Exception3 : DomainException()
}
