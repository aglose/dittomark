package c15

object O { // public
    const val NUMBER = 5 // public
}

private object PO { // private, but constants may be used
    const val TEXT = "text"
}
