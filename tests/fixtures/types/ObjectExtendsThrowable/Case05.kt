package c5

object BanException
object AuthException : CustomException(message = "Authentication failed!")

sealed class DomainException {
    object Exception1 : DomainException()
    object Exception2 : DomainException()
    object Exception3 : DomainException()
}

open class CustomException(message: String)
