package c36

sealed class Result(val value: Int) {
    data class Success(val data: Int) : Result(123)
    data class Failure(val reason: String) : Result(456)
}
