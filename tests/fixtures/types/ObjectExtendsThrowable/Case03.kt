package c3

object ObjectCustomException : CustomException("singleton custom exception")

open class CustomException(message: String) : RuntimeException(message)
