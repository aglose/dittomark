package c7

class BanException : Throwable()
data class AuthException(val code: Int) : RuntimeException()
class ReportedException : Exception()
class FatalException : Error()
class ObjectCustomException : CustomException("singleton custom exception")

sealed class DomainException : RuntimeException() {
    data class Exception1(val prop1: String, val prop2: Boolean) : DomainException()
    class Exception2 : DomainException()
    class Exception3 : DomainException()
}

open class CustomException(message: String)
