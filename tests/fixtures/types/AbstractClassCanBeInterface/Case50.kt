package c50

sealed class Result {
    abstract val x: Int
    internal data class Success(val data: Int, override val x: Int) : Result()
}
