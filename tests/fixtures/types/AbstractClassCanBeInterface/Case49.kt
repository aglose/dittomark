package c49

sealed class Result {
    internal data class Success(val data: Int) : Result()
}
