package c2

fun x() {
    try {
    } catch(e: Exception) {
        if (1 == 1) {
            val b = e !is IllegalArgumentException || (e as IllegalArgumentException) != null
        }
    }
}
