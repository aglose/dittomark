package app.own2

class Member {
    fun TODO(reason: String = ""): Nothing = throw IllegalStateException(reason)
    fun f(): Int = TODO()
    fun g(): Int = TODO("member")
    fun h(): Int = TODO("a", )
}
