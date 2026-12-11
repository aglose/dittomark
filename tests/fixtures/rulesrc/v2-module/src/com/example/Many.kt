package com.example

class Many {
    fun one() = 1
    fun two() = 2

    class Inner {
        fun three() = 3
    }

    fun four() = 4
}

fun five() = 5

class HiddenOne {
    fun inHidden() = 0

    class SigInHidden
}

class Visible {
    fun inVisible() = 0

    class Deeper {
        fun inDeeper() = 1
    }
}
