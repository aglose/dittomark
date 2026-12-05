package c39

sealed class Result {
    fun x() = println("final!") 
    data class Success(val data: Int) : Result()
    data class Failure(val reason: String) : Result()
}
