package c51

sealed class Result {
    abstract val x: Int
    data class Success(val data: Int, override val x: Int) : Result()
    internal data class Loading(override val x: Int) : Result()
    data class Failure(val reason: String, override val x: Int) : Result()
}
