package c34

sealed class Result {
    data class Success(val data: Int) : Result()
}
