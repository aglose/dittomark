package own.invoke

class Action {
    private operator fun invoke() = 1
    private operator fun invoke(a: Int) = a
    fun run() = this()
}

class Holder {
    private val action = Single()
    fun run() = action()
}

class Single {
    operator fun invoke() = 1
}

class Unused {
    private operator fun invoke(a: String) = a
}

class ByName {
    private operator fun invoke(a: Int) = a
    fun run() = this.invoke(1)
}
