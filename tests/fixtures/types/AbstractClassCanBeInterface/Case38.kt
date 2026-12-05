package c38

sealed class Result {
    open fun x() = println("default")
    data class Success(val data: Int) : Result() {
        override fun x() = println("success!")
    }
    data class Failure(val reason: String) : Result()
}
