package c16
open class BaseWithField(val x: Int) : Exception()
class SubException : BaseWithField(1)
