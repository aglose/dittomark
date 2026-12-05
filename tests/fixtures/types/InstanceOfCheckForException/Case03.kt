package c3

fun x() {
    try {
    } catch(e: Exception) {
        val s = ""
        if (s is String || (s as String) != null) {
            val other: Exception? = null
            val b = other !is IllegalArgumentException || (other as IllegalArgumentException) != null
        }
    }
}
