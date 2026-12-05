package c47

sealed class Result {
    val x: Int = 123
    data class Success(val data: Int) : Result()
    data class Failure(val reason: String) : Result()
}
