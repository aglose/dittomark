package c37

sealed class Result {
    abstract fun x()
    data class Success(val data: Int) : Result() {
        override fun x() = println("success!")
    }
    data class Failure(val reason: String) : Result() {
        override fun x() = println("failure...")
    }
}
