package c40

sealed class Result {
    abstract val x: Int
    data class Success(val data: Int, override val x: Int) : Result()
    data class Failure(val reason: String) : Result() {
        override val x = 789
    }
}
