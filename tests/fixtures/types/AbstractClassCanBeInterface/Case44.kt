package c44

const val DEFAULT_CODE = 404

sealed class Result {
    open val code: Int = DEFAULT_CODE
    data class Success(val data: Int, override val code: Int) : Result()
    data class Failure(val reason: String) : Result()
}
