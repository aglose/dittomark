companion object {}

class Outer {
    companion object {}

    class Inner {
        companion object Named {}
    }
}

object Plain

val literal = object : Runnable {
    override fun run() {}
}
