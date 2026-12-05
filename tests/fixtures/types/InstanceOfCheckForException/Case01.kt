package c1

fun x() {
    try {
    } catch(e: Exception) {
        if (e is IllegalArgumentException || (e as IllegalArgumentException) != null) {
            return
        }
    }
}
