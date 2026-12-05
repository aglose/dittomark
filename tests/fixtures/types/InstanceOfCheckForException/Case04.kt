package c4

interface I

fun foo() {
    try {
    } catch(e: Exception) {
        if (e is I || (e as I) != null) {
        }
    }
}
