package c4

fun x() {
    try {
    } finally {
        fun y() {
            return
        }
        y()
    }
}
