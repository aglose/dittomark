package c8

val exception = object : AbstractCustomException() {}

abstract class AbstractCustomException : RuntimeException()
