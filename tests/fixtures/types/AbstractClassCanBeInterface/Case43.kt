package c43

sealed class Result {
    open val code: Int = 404
    data class Success(val data: Int, override val code: Int) : Result()
    data class Failure(val reason: String) : Result()
}
