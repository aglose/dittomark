package c31

sealed class Result {
    data class Success(val data: Int) : Result()
    data class Failure(val reason: String) : Result()
}
